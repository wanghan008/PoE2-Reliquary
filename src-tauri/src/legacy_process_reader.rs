//! Windows x64 read-only PoE2 process reader using the audited poe2radar2 legacy layout.
//! This module never writes to the game process and never injects code.
//! The legacy profile is a compatibility target only; all pointer chains are validated.

#[cfg(target_os = "windows")]
mod win {
    use std::{ffi::c_void, mem::{size_of, zeroed}, ptr::null_mut};

    const PROCESS_VM_READ: u32 = 0x0010;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const TH32CS_SNAPMODULE: u32 = 0x0000_0008;
    const TH32CS_SNAPMODULE32: u32 = 0x0000_0010;
    const INVALID_HANDLE_VALUE: isize = -1;
    const MAX_MODULE_BYTES: usize = 512 * 1024 * 1024;
    const MAX_USER_ADDRESS: u64 = 0x0000_7fff_ffff_ffff;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32, cnt_usage: u32, th32_process_id: u32,
        th32_default_heap_id: usize, th32_module_id: u32, cnt_threads: u32,
        th32_parent_process_id: u32, pc_pri_class_base: i32, dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[repr(C)]
    struct ModuleEntry32W {
        dw_size: u32, th32_module_id: u32, th32_process_id: u32,
        glblcnt_usage: u32, proccnt_usage: u32, mod_base_addr: *mut u8,
        mod_base_size: u32, h_module: *mut c_void,
        sz_module: [u16; 256], sz_exe_path: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn ReadProcessMemory(process: *mut c_void, base: *const c_void, buffer: *mut c_void, size: usize, read: *mut usize) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut c_void;
        fn Process32FirstW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> i32;
        fn Module32FirstW(snapshot: *mut c_void, entry: *mut ModuleEntry32W) -> i32;
    }

    struct Handle(*mut c_void);
    impl Drop for Handle { fn drop(&mut self) { if !self.0.is_null() && self.0 as isize != INVALID_HANDLE_VALUE { unsafe { CloseHandle(self.0); } } } }

    #[derive(Debug, Clone)]
    pub struct ReaderStatus {
        pub pid: u32,
        pub module_base: u64,
        pub module_size: u32,
        pub game_state: u64,
        pub in_game_state: u64,
        pub area_instance: u64,
        pub local_player: u64,
        pub life: Option<VitalPool>,
        pub mana: Option<VitalPool>,
        pub player_world: Option<[f32; 3]>,
        /// Raw row-major 4x4 matrix copied from the legacy Camera object; not yet calibrated
        /// against the Reliquary overlay viewport, so it is diagnostic data only.
        pub camera_matrix: Option<[f32; 16]>,
        pub terrain_width: usize,
        pub terrain_height: usize,
        pub terrain_cells: Vec<u8>,
        pub entities: Vec<LiveEntity>,
        pub status: String,
    }

    #[derive(Debug, Clone, Copy)]
    pub struct PlayerVitalsSnapshot {
        pub pid: u32,
        pub life: Option<VitalPool>,
        pub mana: Option<VitalPool>,
    }

    /// Legacy poe2radar2 VitalStruct values. These offsets are compatibility
    /// data only and must be compared with the in-game HUD before automation.
    #[derive(Debug, Clone, Copy)]
    pub struct VitalPool {
        pub current: u32,
        pub maximum: u32,
    }

    #[derive(Debug, Clone)]
    pub struct LiveEntity {
        pub id: u32,
        pub metadata: String,
        pub world: [f32; 3],
    }

    #[derive(Debug)]
    pub enum ReaderError {
        ProcessNotFound,
        OpenProcessFailed,
        ModuleNotFound,
        ModuleTooLarge,
        ReadFailed,
        NoUniqueGameState,
        NotInGame,
        InvalidTerrain,
    }

    fn read_exact(handle: *mut c_void, address: u64, out: &mut [u8]) -> Result<(), ReaderError> {
        if address < 0x10000 || address > MAX_USER_ADDRESS || out.is_empty() { return Err(ReaderError::ReadFailed); }
        let mut got = 0usize;
        let ok = unsafe { ReadProcessMemory(handle, address as *const c_void, out.as_mut_ptr() as *mut c_void, out.len(), &mut got) };
        if ok == 0 || got != out.len() { return Err(ReaderError::ReadFailed); }
        Ok(())
    }

    fn u64_at(h: *mut c_void, a: u64) -> Result<u64, ReaderError> { let mut b=[0;8]; read_exact(h,a,&mut b)?; Ok(u64::from_le_bytes(b)) }
    fn u32_at(h: *mut c_void, a: u64) -> Result<u32, ReaderError> { let mut b=[0;4]; read_exact(h,a,&mut b)?; Ok(u32::from_le_bytes(b)) }
    fn i32_at(h: *mut c_void, a: u64) -> Result<i32, ReaderError> { Ok(u32_at(h,a)? as i32) }
    fn ptr(h: *mut c_void, a: u64) -> u64 { u64_at(h,a).ok().filter(|p| *p >= 0x10000 && *p <= MAX_USER_ADDRESS).unwrap_or(0) }

    fn utf16_at(h: *mut c_void, address: u64, max: usize) -> String {
        if address == 0 { return String::new(); }
        let mut bytes=vec![0u8; max.saturating_mul(2)];
        if read_exact(h,address,&mut bytes).is_err() { return String::new(); }
        let words: Vec<u16> = bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0],b[1]])).take_while(|c| *c != 0).collect();
        String::from_utf16_lossy(&words)
    }

    // MSVC std::wstring: SSO buffer at object address for len < 8, heap pointer otherwise; size @ +0x10.
    fn std_wstring(h: *mut c_void, object: u64, max: usize) -> String {
        let len = match i32_at(h, object + 0x10) { Ok(v) if v > 0 && (v as usize) <= max => v as usize, _ => return String::new() };
        let data = if len < 8 { object } else { ptr(h, object) };
        utf16_at(h, data, len.min(max))
    }

    fn find_process() -> Result<u32, ReaderError> {
        let snap=Handle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0) });
        if snap.0.is_null() || snap.0 as isize == INVALID_HANDLE_VALUE { return Err(ReaderError::ProcessNotFound); }
        let mut e: ProcessEntry32W=unsafe{zeroed()}; e.dw_size=size_of::<ProcessEntry32W>() as u32;
        let mut found=Vec::new();
        let mut ok=unsafe{Process32FirstW(snap.0,&mut e)};
        while ok != 0 {
            let name=String::from_utf16_lossy(&e.sz_exe_file).trim_end_matches('\0').to_ascii_lowercase();
            if ["pathofexile.exe","pathofexilesteam.exe","pathofexile_x64.exe","pathofexile_kg.exe","pathofexileegs.exe"].contains(&name.as_str()) {
                found.push(e.th32_process_id);
            }
            ok=unsafe{Process32NextW(snap.0,&mut e)};
        }
        if found.len()!=1 { return Err(ReaderError::ProcessNotFound); }
        Ok(found[0])
    }

    fn main_module(pid:u32)->Result<(u64,u32),ReaderError>{
        let snap=Handle(unsafe{CreateToolhelp32Snapshot(TH32CS_SNAPMODULE|TH32CS_SNAPMODULE32,pid)});
        if snap.0.is_null() || snap.0 as isize==INVALID_HANDLE_VALUE { return Err(ReaderError::ModuleNotFound); }
        let mut m:ModuleEntry32W=unsafe{zeroed()}; m.dw_size=size_of::<ModuleEntry32W>() as u32;
        if unsafe{Module32FirstW(snap.0,&mut m)}==0 { return Err(ReaderError::ModuleNotFound); }
        Ok((m.mod_base_addr as u64,m.mod_base_size))
    }

    fn read_module(h:*mut c_void, base:u64, size:u32)->Result<Vec<u8>,ReaderError>{
        if size==0 || size as usize>MAX_MODULE_BYTES { return Err(ReaderError::ModuleTooLarge); }
        let mut bytes=vec![0;size as usize]; read_exact(h,base,&mut bytes)?; Ok(bytes)
    }

    fn read_u16(image: &[u8], offset: usize) -> Option<u16> {
        Some(u16::from_le_bytes(image.get(offset..offset.checked_add(2)?)?.try_into().ok()?))
    }

    fn read_u32(image: &[u8], offset: usize) -> Option<u32> {
        Some(u32::from_le_bytes(image.get(offset..offset.checked_add(4)?)?.try_into().ok()?))
    }

    /// Locate the loaded PE image's executable .text section. AOB scans must not search
    /// headers, resources, or writable data sections.
    fn pe_text_range(image: &[u8]) -> Result<std::ops::Range<usize>, ReaderError> {
        if image.get(0..2) != Some(b"MZ") { return Err(ReaderError::ModuleNotFound); }
        let pe = read_u32(image, 0x3c).ok_or(ReaderError::ModuleNotFound)? as usize;
        if image.get(pe..pe.saturating_add(4)) != Some(b"PE\0\0") {
            return Err(ReaderError::ModuleNotFound);
        }
        let section_count = read_u16(image, pe + 6).ok_or(ReaderError::ModuleNotFound)? as usize;
        let optional_size = read_u16(image, pe + 20).ok_or(ReaderError::ModuleNotFound)? as usize;
        if section_count == 0 || section_count > 96 { return Err(ReaderError::ModuleNotFound); }
        let sections = pe.checked_add(24).and_then(|v| v.checked_add(optional_size))
            .ok_or(ReaderError::ModuleNotFound)?;
        for index in 0..section_count {
            let at = sections.checked_add(index.checked_mul(40).ok_or(ReaderError::ModuleNotFound)?)
                .ok_or(ReaderError::ModuleNotFound)?;
            let header = image.get(at..at.checked_add(40).ok_or(ReaderError::ModuleNotFound)?)
                .ok_or(ReaderError::ModuleNotFound)?;
            if &header[0..5] != b".text" { continue; }
            let virtual_size = u32::from_le_bytes(header[8..12].try_into().unwrap()) as usize;
            let virtual_address = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
            let raw_size = u32::from_le_bytes(header[16..20].try_into().unwrap()) as usize;
            let size = if virtual_size == 0 { raw_size } else { virtual_size };
            let end = virtual_address.checked_add(size).ok_or(ReaderError::ModuleNotFound)?;
            if size == 0 || end > image.len() { return Err(ReaderError::ModuleNotFound); }
            return Ok(virtual_address..end);
        }
        Err(ReaderError::ModuleNotFound)
    }

    fn scan_game_state_slots(image: &[u8], base: u64) -> Result<Vec<u64>, ReaderError> {
        // Full GameHelper2/Radar signature; the jnz displacement and call target are wildcards.
        const PATTERN: [Option<u8>; 31] = [
            Some(0x48), Some(0x39), Some(0x2d), None, None, None, None,
            Some(0x0f), Some(0x85), None, None, None, None,
            Some(0xb9), None, None, None, None,
            Some(0xe8), None, None, None, None,
            Some(0x48), Some(0x8b), Some(0xf8),
            Some(0x48), Some(0x89), Some(0x44), Some(0x24), Some(0x50),
        ];
        let text = pe_text_range(image)?;
        let code = &image[text.clone()];
        let mut candidates = Vec::new();
        if code.len() < PATTERN.len() { return Err(ReaderError::NoUniqueGameState); }
        for i in 0..=code.len() - PATTERN.len() {
            if PATTERN.iter().enumerate().all(|(j, expected)| expected.map(|b| code[i + j] == b).unwrap_or(true)) {
                let disp = i32::from_le_bytes(code[i + 3..i + 7].try_into().unwrap()) as i64;
                let match_rva = text.start as i64 + i as i64;
                let slot = (base as i64).checked_add(match_rva + 7)
                    .and_then(|v| v.checked_add(disp)).unwrap_or(0);
                if slot >= 0x10000 && slot as u64 <= MAX_USER_ADDRESS {
                    candidates.push(slot as u64);
                }
            }
        }
        candidates.sort_unstable();
        candidates.dedup();
        if candidates.is_empty() { Err(ReaderError::NoUniqueGameState) } else { Ok(candidates) }
    }

    fn resolve_game_state(h:*mut c_void, slot:u64)->Result<(u64,u64,u64),ReaderError>{
        let gs=ptr(h,slot);
        if gs==0 { return Err(ReaderError::NotInGame); }
        // First element of GameState.CurrentStatePtr StdVector, then fallback to 12 inline slots.
        let vec=ptr(h,gs+0x08);
        let mut candidates=Vec::new();
        if vec!=0 { candidates.push(ptr(h,vec)); }
        for i in 0..12 { candidates.push(ptr(h,gs+0x48+i*0x10)); }
        let mut valid=Vec::new();
        for igs in candidates {
            if igs==0 {continue}
            let area=ptr(h,igs+0x2a0);
            if area==0 {continue}
            let player=ptr(h,area+0x5d0);
            if player==0 {continue}
            let details=ptr(h,player+0x08);
            if details==0 {continue}
            let metadata=std_wstring(h,details+0x08,1024);
            if metadata.starts_with("Metadata/") { valid.push((igs,area,player)); }
        }
        valid.sort_unstable(); valid.dedup();
        if valid.len()==1 { Ok(valid[0]) } else { Err(ReaderError::NotInGame) }
    }

    fn component(h:*mut c_void, entity:u64, wanted:&str)->u64{
        let details=ptr(h,entity+0x08); if details==0{return 0}
        let lookup=ptr(h,details+0x28); if lookup==0{return 0}
        let first=ptr(h,entity+0x10); let last=ptr(h,entity+0x18);
        if first==0 || last<=first || (last-first)/8>256{return 0}
        let bfirst=ptr(h,lookup+0x28); let blast=ptr(h,lookup+0x30);
        if bfirst==0 || blast<=bfirst || (blast-bfirst)/0x10>256{return 0}
        for i in 0..((blast-bfirst)/0x10) {
            let e=bfirst+i*0x10; let name=ptr(h,e);
            let index=i32_at(h,e+8).unwrap_or(-1);
            if index<0 || (index as u64)>=(last-first)/8 {continue}
            if name!=0 {
                // Component names are UTF-8 byte strings, not UTF-16.
                let mut raw=[0u8;32];
                if read_exact(h,name,&mut raw).is_ok() {
                    let end=raw.iter().position(|b|*b==0).unwrap_or(raw.len());
                    if std::str::from_utf8(&raw[..end]).ok()==Some(wanted) {
                        return ptr(h,first+(index as u64)*8);
                    }
                }
            }
        }
        0
    }

    fn entity_metadata(h:*mut c_void, entity:u64)->String{
        let d=ptr(h,entity+0x08); if d==0{return String::new()}
        std_wstring(h,d+0x08,1024)
    }

    fn read_vital_pool(
        h: *mut c_void,
        life_component: u64,
        expected_owner: u64,
        offset: u64,
    ) -> Option<VitalPool> {
        if life_component == 0 || expected_owner == 0 { return None; }
        // poe2radar2 legacy profile: Life.Owner@+0x08. Reject a component
        // whose owner back-pointer does not match the resolved local player.
        if ptr(h, life_component + 0x08) != expected_owner { return None; }
        // VitalStruct Max@+0x2C, Current@+0x30.
        let maximum = u32_at(h, life_component + offset + 0x2C).ok()?;
        let current = u32_at(h, life_component + offset + 0x30).ok()?;
        if maximum == 0 || maximum > 10_000_000 || current > maximum { return None; }
        Some(VitalPool { current, maximum })
    }

    fn entity_world(h:*mut c_void, entity:u64)->Option<[f32;3]>{
        let r=component(h,entity,"Render"); if r==0{return None}
        let mut b=[0u8;12]; read_exact(h,r+0x138,&mut b).ok()?;
        let v=[
            f32::from_le_bytes(b[0..4].try_into().ok()?),
            f32::from_le_bytes(b[4..8].try_into().ok()?),
            f32::from_le_bytes(b[8..12].try_into().ok()?),
        ];
        if v.iter().all(|x|x.is_finite() && x.abs()<10_000_000.0) {Some(v)} else {None}
    }

    fn read_camera_matrix(h: *mut c_void, in_game_state: u64) -> Option<[f32; 16]> {
        // Radar Poe2Offsets: InGameState.Camera=0x378, Camera.WorldToScreenMatrix=0x1A0.
        let camera = ptr(h, in_game_state + 0x378);
        if camera == 0 { return None; }
        let mut bytes = [0u8; 64];
        read_exact(h, camera + 0x1A0, &mut bytes).ok()?;
        let mut matrix = [0.0f32; 16];
        for (index, chunk) in bytes.chunks_exact(4).enumerate() {
            matrix[index] = f32::from_le_bytes(chunk.try_into().ok()?);
        }
        if matrix.iter().all(|value| value.is_finite() && value.abs() < 1.0e8)
            && matrix.iter().any(|value| value.abs() > 1.0e-8) {
            Some(matrix)
        } else {
            None
        }
    }

    fn read_terrain(h:*mut c_void, area:u64)->Result<(usize,usize,Vec<u8>),ReaderError>{
        let t=area+0x8d0; let first=ptr(h,t+0xd0); let last=ptr(h,t+0xd8);
        let bpr=i32_at(h,t+0x130).map_err(|_|ReaderError::InvalidTerrain)?;
        if first==0 || last<=first || bpr<=0 || bpr>32768 || last-first>64*1024*1024 {return Err(ReaderError::InvalidTerrain)}
        let len=(last-first) as usize;
        if len%(bpr as usize)!=0{return Err(ReaderError::InvalidTerrain)}
        let height=len/(bpr as usize); let width=bpr as usize*2;
        if width==0 || height==0 || width>65536 || height>65536{return Err(ReaderError::InvalidTerrain)}
        let mut raw=vec![0;len]; read_exact(h,first,&mut raw).map_err(|_|ReaderError::InvalidTerrain)?;
        let mut cells=Vec::with_capacity(width*height);
        for byte in raw { cells.push(u8::from(byte&0x0f!=0)); cells.push(u8::from(byte>>4!=0)); }
        Ok((width,height,cells))
    }

    fn read_awake_entities(h:*mut c_void, area:u64)->Vec<LiveEntity>{
        let map=area+0x6f0; let head=ptr(h,map); let size=i32_at(h,map+8).unwrap_or(0);
        if head==0 || size<=0 || size>100_000{return Vec::new()}
        let root=ptr(h,head+8); let mut stack=vec![root]; let mut seen=std::collections::HashSet::new();
        let mut result=Vec::new();
        while let Some(node)=stack.pop(){
            if node==0 || node==head || !seen.insert(node) || seen.len()>200_000 {continue}
            let mut b=[0u8;0x30]; if read_exact(h,node,&mut b).is_err(){continue}
            if b[0x19]!=0 {continue}
            let left=u64::from_le_bytes(b[0..8].try_into().unwrap());
            let right=u64::from_le_bytes(b[16..24].try_into().unwrap());
            let id=u32::from_le_bytes(b[0x20..0x24].try_into().unwrap());
            let entity=u64::from_le_bytes(b[0x28..0x30].try_into().unwrap());
            stack.push(left); stack.push(right);
            if entity==0 || id>=0x4000_0000 {continue}
            let metadata=entity_metadata(h,entity);
            if metadata.is_empty(){continue}
            if let Some(world)=entity_world(h,entity){result.push(LiveEntity{id,metadata,world});}
        }
        result
    }

    pub struct ReaderSession {
        process: Handle,
        pid: u32,
        module_base: u64,
        module_size: u32,
        game_state_slot: u64,
    }

    impl ReaderSession {
        /// Attach once and resolve the legacy root signature once. The process handle remains
        /// read-only and is reused for subsequent polling ticks.
        pub fn attach() -> Result<Self, ReaderError> {
            let pid = find_process()?;
            let process = Handle(unsafe { OpenProcess(PROCESS_VM_READ | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) });
            if process.0.is_null() { return Err(ReaderError::OpenProcessFailed); }
            let (module_base, module_size) = main_module(pid)?;
            let image = read_module(process.0, module_base, module_size)?;
            let slots = scan_game_state_slots(&image, module_base)?;
            let mut validated = Vec::new();
            for slot in slots {
                if let Ok((igs, area, player)) = resolve_game_state(process.0, slot) {
                    let game_state = ptr(process.0, slot);
                    if game_state != 0 { validated.push((slot, game_state, igs, area, player)); }
                }
            }
            validated.sort_unstable();
            validated.dedup();
            if validated.len() != 1 { return Err(ReaderError::NoUniqueGameState); }
            Ok(Self {
                process,
                pid,
                module_base,
                module_size,
                game_state_slot: validated[0].0,
            })
        }

        /// Read only player vitals for the automatic flask worker. This avoids
        /// copying terrain and enumerating entities on every short polling tick.
        pub fn read_vitals(&mut self) -> Result<PlayerVitalsSnapshot, ReaderError> {
            let (_igs, _area, player) = resolve_game_state(self.process.0, self.game_state_slot)?;
            let life_component = component(self.process.0, player, "Life");
            Ok(PlayerVitalsSnapshot {
                pid: self.pid,
                life: read_vital_pool(self.process.0, life_component, player, 0x1B0),
                mana: read_vital_pool(self.process.0, life_component, player, 0x208),
            })
        }

        /// Read one live snapshot from the already attached process.
        pub fn read_snapshot(&mut self) -> Result<ReaderStatus, ReaderError> {
            let (igs, area, player) = resolve_game_state(self.process.0, self.game_state_slot)?;
            let game_state = ptr(self.process.0, self.game_state_slot);
            if game_state == 0 { return Err(ReaderError::NotInGame); }
            let player_world = entity_world(self.process.0, player);
            let life_component = component(self.process.0, player, "Life");
            // Legacy offsets from poe2radar2 Poe2Offsets.Life (2026-06 profile).
            let life = read_vital_pool(self.process.0, life_component, player, 0x1B0);
            let mana = read_vital_pool(self.process.0, life_component, player, 0x208);
            let camera_matrix = read_camera_matrix(self.process.0, igs);
            let (terrain_width, terrain_height, terrain_cells) = read_terrain(self.process.0, area)?;
            let entities = read_awake_entities(self.process.0, area);
            Ok(ReaderStatus {
                pid: self.pid,
                module_base: self.module_base,
                module_size: self.module_size,
                game_state,
                in_game_state: igs,
                area_instance: area,
                local_player: player,
                life,
                mana,
                player_world,
                camera_matrix,
                terrain_width,
                terrain_height,
                terrain_cells,
                entities,
                status: "旧版只读数据已读取；当前客户端版本仍需实机校验".into(),
            })
        }
    }

    pub fn read_once() -> Result<ReaderStatus, ReaderError> {
        let mut session = ReaderSession::attach()?;
        session.read_snapshot()
    }
}

#[cfg(target_os = "windows")]
pub use win::{read_once, LiveEntity, PlayerVitalsSnapshot, ReaderError, ReaderSession, ReaderStatus, VitalPool};

#[cfg(not(target_os = "windows"))]
pub fn read_once() -> Result<(), &'static str> { Err("PoE2 legacy process reader is Windows-only") }
