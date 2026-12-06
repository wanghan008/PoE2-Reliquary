/**
 * Simplified Chinese UI layer.
 *
 * Translate presentation text only. Game item names, modifier text, API payloads,
 * identifiers, hotkey values and internal commands intentionally remain untouched.
 */
const TEXT: Record<string, string> = {
  "Profile": "角色配置", "Scan": "物品扫描", "Trade": "交易市场",
  "Campaign": "剧情计时", "Notes": "备忘录", "Atlas": "异界地图",
  "Data": "数据", "Settings": "设置", "Temple": "神庙规划",
  "First Run Setup": "首次设置", "Connect your build": "关联你的角色配置",
  "Paste a public PoE.ninja character link or a PoB export/readable build text. Reliquary uses it locally to pick safer map warnings.": "粘贴公开的 PoE.ninja 角色链接，或 PoB 导出代码/可读的角色配置文本。Reliquary 会在本地分析角色配置，用于提供更合适的地图危险提示。",
  "Build fingerprint": "BD 特征分析", "Change": "更改", "Update Build Source": "更新角色配置来源",
  "Character": "角色", "Attributes": "属性", "Movement Speed": "移动速度", "Charges": "充能",
  "Defensive": "防御属性", "Life": "生命", "Energy Shield": "能量护盾", "Mana": "魔力",
  "Spirit": "精魂", "Armour": "护甲", "Evasion Rating": "闪避值", "Evade Chance": "闪避率",
  "Deflection Rating": "偏转值", "Deflect Chance": "偏转率", "Physical Taken As": "物理伤害转化",
  "Resistances": "抗性", "Simulated": "模拟数据", "Effective Health Pool": "有效生命池",
  "Max Hit": "最大承伤", "Skill DPS Estimation": "技能秒伤估算",
  "Import a build to show detected skills.": "导入角色配置后显示识别到的技能。",
  "No character linked": "尚未关联角色", "No build fingerprint yet": "尚未生成 BD 特征",
  "Import a PoE.ninja URL or PoB code": "导入 PoE.ninja 链接或 PoB 代码",
  "PoE.ninja identity imported": "已导入 PoE.ninja 角色信息",
  "PoB imported; calculated stats unavailable": "已导入 PoB；暂无法获取计算属性",
  "Manual profile": "手动配置", "Level": "等级",
  "Waiting for clipboard scan": "等待剪贴板扫描",
  "Hover an item in PoE2 and press": "将鼠标悬停在 PoE2 物品上，然后按下",
  "The parsed item and hazard profile will land here.": "解析出的物品信息和危险词缀分析将在此显示。",
  "Important Notice": "重要提示", "trade filters active": "个交易筛选条件已启用",
  "Click any stat or mod to rebuild search": "点击任意属性或词缀以重新生成搜索条件",
  "Clear": "清除", "Exchange Mode": "兑换模式", "Hazards detected": "已检测到危险词缀",
  "Modifiable": "可筛选", "Search profile": "搜索匹配模式",
  "Rebuild trade search with this item value": "使用此物品数值重新生成交易搜索",
  "Editable Search Values": "可编辑的搜索数值", "Price": "价格", "Account": "账号",
  "Listed": "上架时间", "View": "查看", "Click to inspect this exact listing": "点击查看这条挂单的详细信息",
  "Personal": "个人", "Market Board": "市场行情", "Favorites": "收藏",
  "General": "常规", "Search": "搜索", "Search items...": "搜索物品...",
  "Refresh": "刷新", "Item": "物品", "Quantity": "数量", "History": "历史",
  "Actions": "操作", "Shared Economy Tape": "全服市场行情",
  "Market comparison period": "行情比较周期", "Biggest Winners": "涨幅榜",
  "Biggest Losers": "跌幅榜", "Strongest risk-adjusted gains": "风险调整后涨幅最高",
  "Sharpest risk-adjusted declines": "风险调整后跌幅最大",
  "Market winners": "市场涨幅榜", "Market losers": "市场跌幅榜",
  "No positive movers cleared confidence checks.": "暂无通过可信度检查的上涨项目。",
  "No negative movers cleared confidence checks.": "暂无通过可信度检查的下跌项目。",
  "High": "高", "Med": "中", "Low": "低",
  "Loading shared market history...": "正在加载共享市场历史数据...",
  "Shared market feed is not available yet.": "共享市场数据暂不可用。",
  "Building market baseline": "正在建立市场基准",
  "Reliquary will not rank movers until the shared comparison window is complete.": "共享比较周期完成前，Reliquary 不会对行情涨跌进行排名。",
  "Offline · using last valid snapshot": "离线 · 正在使用上一次有效快照",
  "Cached shared feed": "共享数据缓存", "Waiting for shared snapshot": "等待共享数据快照",
  "Waiting for cached exchange snapshot": "等待缓存的交易数据快照",
  "Last updated at": "最近更新于", "local watchlist cache": "本地收藏缓存",
  "Pin visible": "收藏当前列表", "Atlas focus": "异界地图目标",
  "No stash coordinates found": "未找到仓库坐标",
  "Listing Preview": "挂单预览",
  "Click the": "点击", "button on a marketplace row to inspect that fetched listing.": "按钮可查看已获取挂单的详细信息。",
  "Seller": "卖家", "Listed as": "标价", "partial": "部分匹配",
  "Current value": "当前数值", "Minimum value": "最小值", "Maximum value": "最大值",
  "MAX": "最大值", "Exalted Orb Equivalent": "崇高石等价", "Exalted or Divine Orbs": "崇高石或神圣石",
  "Very Low": "极低", "Moderate": "中等",
  "No fetched listings have a listed buyout price.": "获取到的挂单中没有标明一口价的物品。",
  "No fetched listings are priced in Exalted or Divine Orbs.": "获取到的挂单中没有以崇高石或神圣石标价的物品。",
  "No fetched listings match the selected item specifications.": "没有找到符合所选物品属性的挂单。",
  "No fetched listings are priced in": "没有找到以指定货币标价的挂单：",
  "Import": "导入", "Import PoB/Text": "导入 PoB/文本",
  "PoE.ninja character URL": "PoE.ninja 角色链接",
  "PoB export code or readable build text": "PoB 导出代码或可读的角色配置文本",
  "Paste a PoB export code or readable build text.": "粘贴 PoB 导出代码或可读的角色配置文本。",
  "Waiting for item": "等待物品", "Trade Mode": "交易模式",
  "Ctrl+C scan items": "Ctrl+C 扫描物品", "Risk:": "风险：",
  "No campaign checklist for this zone.": "当前区域没有剧情清单。",
  "No pinned or due notes.": "没有置顶或到期的备忘事项。",
  "Mark note complete": "标记备忘事项为完成", "Done": "完成",
  "checked": "已勾选", "LIST": "清单",
  "Discord Rich Presence": "Discord 游戏状态显示",
  "Enable Discord Rich Presence": "启用 Discord 游戏状态显示",
  "Off": "关闭", "On": "开启",
  "Accent Hue": "主题色相", "Panel Opacity": "面板不透明度",
  "Saturation": "饱和度", "Visual Settings": "视觉设置",
  "Reset": "重置", "Reset Visual Settings": "重置视觉设置",
  "Scan Shortcut": "物品扫描快捷键", "Waystone Shortcut": "地图石扫描快捷键",
  "Trade Shortcut": "交易搜索快捷键", "Custom Item Scan": "自定义物品扫描",
  "Waystone Scan": "地图石扫描", "Trade Search": "交易搜索",
  "Show your character, level, current campaign area, hideout, or map on Discord. Confirmed OCR mechanics may appear beside the map name.": "在 Discord 上显示角色、等级、当前剧情区域、藏身处或地图。已确认的 OCR 识别机制可能显示在地图名称旁。",
  "Checking Discord availability...": "正在检查 Discord 连接状态...",
  "Unable to save local visual settings.": "无法保存本地视觉设置。",
  "Unable to save Atlas focus locally.": "无法在本地保存异界地图目标。",
  "Refreshing exchange snapshot...": "正在刷新兑换市场数据...",
  "Refresh exchange snapshot": "刷新兑换市场数据",
  "Loading": "正在加载", "Copied": "已复制", "Saved": "已保存",
  "No data": "暂无数据", "Unknown": "未知", "Unknown item": "未知物品",
  "Unknown Map": "未知地图", "Standard": "标准", "Hardcore": "专家",
  "trade only": "仅交易", "exchange/data": "兑换/数据", "trade live": "交易可用",
  "data only": "仅数据", "discovered": "已发现", "indexed": "已索引",
  "Timer": "计时器", "Map Runs": "地图记录", "Deaths": "死亡次数",
  "Are you sure?": "确定要执行吗？", "Reset All": "全部重置", "Reset Map History": "重置地图历史",
  "Select an act": "选择章节", "No zones for this act.": "本章节没有区域数据。",
  "No endgame map runs recorded yet. Enter a map to start tracking.": "尚无终局地图记录。进入地图后将开始追踪。",
  "In progress": "进行中", "Recent Map Runs": "最近地图记录",
  "Avg deaths": "平均死亡次数", "Reset History": "重置历史",
  "No notes here yet.": "这里还没有备忘事项。",
  "Add a link, checklist, or reminder. Pin important ones to surface them under line mode.": "添加链接、清单或提醒。将重要事项置顶后，可在精简模式下显示。",
  "Reliquary Notes": "Reliquary 备忘录", "Reminders, links, and quick checklists": "提醒、链接与快捷清单",
  "Pinned and due items can surface below line mode without crowding the main overlay.": "置顶和到期事项可显示在精简模式下方，不会挤占主界面。",
  "line pins": "条精简栏置顶事项", "Quick Add": "快速添加",
  "Task, link, or reminder...": "任务、链接或提醒...", "Optional link": "可选链接",
  "Checklist lines, one per row": "清单内容，每行一项", "Pin under line mode": "在精简模式下置顶显示",
  "Add Note": "添加备忘", "Open link": "打开链接", "Pinned": "已置顶",
  "Unpin": "取消置顶", "Pin": "置顶", "Delete": "删除", "Toggle note": "切换备忘完成状态", "Today": "今天", "Scheduled": "已安排", "Links": "链接", "All": "全部",
  "Sources": "数据来源", "Live data health": "实时数据状态", "Rates": "汇率",
  "Exchange-rate normalization cache.": "兑换汇率标准化缓存。",
  "World Areas": "世界区域", "PoE2DB Adapter": "PoE2DB 数据适配器",
  "Freshness": "数据新鲜度", "Tier Quality": "词缀阶级质量",
  "Prefix/suffix labels only show when source data proves them.": "仅在来源数据能够确认时显示前缀/后缀标签。",
  "Debug Log": "调试日志", "Trade diagnostics": "交易诊断",
  "League Catalog": "赛季目录", "PoE2DB Data Feed": "PoE2DB 数据源",
  "Early league/item signal": "赛季与物品早期数据",
  "Building merged league catalog...": "正在构建合并赛季目录...",
  "Listening to PoE2DB league data...": "正在读取 PoE2DB 赛季数据...",
  "Cache path unavailable": "缓存路径不可用", "unknown time": "时间未知",
  "Overview": "总览", "Waystone Safety": "地图石安全", "Danger Profile": "危险配置",
  "Endgame Focus": "终局目标", "Run History": "刷图历史", "Next Action": "下一步操作",
  "Clear armed waystone": "清除已准备的地图石", "Read Tab overlay": "读取 Tab 地图面板",
  "No profile warnings": "当前配置无危险提示", "No waystone safety data": "暂无地图石安全数据",
  "Copy a waystone or use Tab OCR during a map to make this panel useful.": "复制地图石，或在地图中使用 Tab OCR 读取信息，以启用此面板。",
  "Build Profile": "角色配置",
  "Active": "当前启用", "safety rules": "条安全规则",
  "Selected Focus": "当前目标", "Current Boss": "当前首领", "Fortress Scout": "堡垒侦察",
  "Manual": "手动", "checklist": "清单", "Checklist": "检查清单",
  "done": "已完成", "Run Notes": "刷图备注", "Manual tracker": "手动追踪",
  "Stored locally on this machine. No account sync, no hidden automation.": "仅保存在本机，不进行账号同步，也没有隐藏的自动化操作。",
  "Boss / Fortress Placeholder": "首领/堡垒信息占位",
  "Useful, honest placeholders": "待完善的信息", "Boss": "首领", "Fortress": "堡垒",
  "Area": "区域", "Risk": "风险", "No active map": "当前没有激活的地图",
  "Manual note only": "仅支持手动备注",
  "Mapping log": "刷图日志", "Clear History": "清空历史",
  "Click again to clear": "再次点击以清空", "No Atlas runs recorded yet. Enter a generated map to start the local run history.": "尚无异界地图记录。进入生成的地图后，将开始记录本地刷图历史。",
  "Build-breaking": "构筑致命", "Usually reroll": "通常建议重洗",
  "Danger": "危险", "High-risk for profile": "对当前构筑风险较高",
  "Warning": "警告", "Playable but notable": "可以挑战，但需注意",
  "No warnings": "无危险提示", "Armed": "已准备", "Stale": "已过期",
  "Pending": "待确认", "OCR partial": "OCR 部分识别", "OCR confirmed": "OCR 已确认",
  "Area-only": "仅区域信息", "This run consumed an explicitly armed waystone.": "本次地图使用了已明确准备的地图石。",
  "A waystone existed, but it was too old to trust.": "检测到地图石，但记录时间过久，可信度较低。",
  "A waystone is armed and waiting for the next generated map.": "地图石已准备，等待进入下一张生成的地图。",
  "The run was enriched by a low-confidence Tab overlay read.": "本次刷图信息由低置信度的 Tab 面板识别结果补充。",
  "The run was enriched by a confirmed Tab overlay read.": "本次刷图信息由已确认的 Tab 面板识别结果补充。",
  "Client.txt detected the area, but no waystone was armed.": "已通过 Client.txt 检测到区域，但没有准备地图石。",
  "Arm a waystone before entering a map.": "进入地图前请先准备地图石。",
  "Waystone armed.": "地图石已准备。",
  "No waystone risk": "无地图石风险", "Active now": "当前进行中",
  "Overlay feel": "界面外观", "Visual controls apply instantly and stay local to this machine.": "外观设置立即生效，并仅保存在本机。",
  "Reset visuals": "重置外观",
  "Defaults to Reliquary red. Warnings stay red even when the accent changes.": "默认使用 Reliquary 红色。即使更改主题色，危险提示仍保持红色。",
  "Panel Transparency": "面板透明度",
  "Changes only the OLED shell behind the readable cards. At 100%, the shell can disappear completely.": "仅调整信息卡片后方的 OLED 背板透明度。设置为 100% 时，背板将完全透明。",
  "Full color at 100%. Slide to 0% for pure grayscale, or push past 100% for vivid colorways.": "100% 为标准色彩；调至 0% 可变为纯灰度，超过 100% 则会增强色彩。",
  "Item Metadata Hotkey": "物品信息扫描快捷键",
  "Copies the hovered item into Scan for pricing and market checks.": "将鼠标悬停的物品复制到扫描页，用于估价和市场查询。",
  "Waystone Metadata Hotkey": "地图石信息扫描快捷键",
  "Copies the hovered waystone into Atlas and arms it for the next map. It does not replace the item scan card.": "将鼠标悬停的地图石复制到异界地图页，并为下一张地图做好准备。此操作不会替换物品扫描卡片。",
  "Trade Search Hotkey": "交易搜索快捷键",
  "Copies the hovered item into the trade search.": "将鼠标悬停的物品复制到交易搜索。",
  "Example: fortress path east, skip chilled ground maps, save logbooks for later.": "例如：堡垒路线向东，跳过冰缓地面地图，日志留待之后使用。",
  "No recognized map modifier lines yet.": "尚未识别到地图词缀。",
  "reward": "奖励", "warnings": "条警告", "warning": "警告", "danger": "危险", "Waypoint": "传送点",
  "Quality summary waiting for source-truth refresh.": "等待刷新权威数据质量摘要。",
  "Cache path appears once the adapter writes its snapshot.": "适配器写入快照后将在此显示缓存路径。",
  "Log path loading...": "正在加载日志路径...",
  "The first published snapshot has not landed.": "尚未发布第一份数据快照。",
  "Waiting for PoE2DB source-truth cache...": "正在等待 PoE2DB 权威数据缓存...",

  // Window chrome, modal/preview controls, tooltips and accessibility text.
  "Trade league": "交易赛季", "Line mode": "精简模式", "Exit": "退出",
  "Overlay panels": "悬浮面板", "Clickable item specifications": "可点击的物品属性",

  "Copy a stash pricing note from the median estimate": "复制基于中位数估价的仓库备注",
  "Open latest filtered search": "打开最近一次筛选搜索",
  "Filter listings by buyout price mode": "按一口价模式筛选挂单",
  "Normalize listing prices into currency": "将挂单价格换算为指定货币",
  "Listed time": "上架时间", "Exchange pricing is not wired yet": "兑换物品估价功能尚未接入",
 "Search exchange items": "搜索兑换物品",
  "Automatic flasks": "自动药剂",
  "Enable automatic flasks": "启用自动药剂",
  "Life flask": "生命药剂",
  "Mana flask": "魔力药剂",
  "Life threshold": "生命触发阈值",
  "Mana threshold": "魔力触发阈值",
  "Life flask slot": "生命药剂槽位",
  "Mana flask slot": "魔力药剂槽位",
  "Minimum trigger interval": "最小触发间隔",
  "Combat automation": "战斗辅助",
  "Current life percentage trigger.": "当前生命百分比达到该值时触发。",
  "Current mana percentage trigger.": "当前魔力百分比达到该值时触发。",
  "Use the configured slot when life is at or below the threshold.": "生命值低于或等于阈值时使用指定槽位。",
  "Use the configured slot when mana is at or below the threshold.": "魔力值低于或等于阈值时使用指定槽位。",
  "Prevents repeated triggers for the same flask slot.": "防止同一药剂槽短时间内重复触发。",
  "Master switch. Leave off until live data and permitted input handling are validated.": "总开关。实时数据和合规输入方式验证完成前，请保持关闭。",
  "Configure life and mana thresholds. This module is disabled by default and currently saves settings only; live game-state reading and input integration are not active.": "配置生命与魔力百分比阈值。默认关闭；当前仅保存设置，尚未启用游戏数据读取或按键操作。",
  "Current life/mana settings are saved only; live game data and input are not connected.": "当前仅保存设置，尚未连接游戏实时生命/魔力数据，也不会发送按键。",
  "0.5 秒": "0.5 秒",
  "Checklist progress": "清单进度",


  "Remove from Favorites": "从收藏中移除", "Pin to Favorites": "添加到收藏",
  "Soon": "即将推出",
  "Prices in": "价格单位：", "equivalent": "等价",
  "Trade league set to": "交易赛季已设置为",
  "Cannot pin until this exchange category has cached data.": "该兑换类别缓存数据尚未就绪，暂时无法收藏。",
  "Load an Atlas focus category before pinning its visible entries.": "请先加载异界地图目标类别，再收藏当前显示的条目。",
  "No visible exchange entries to pin.": "当前没有可收藏的兑换条目。",
  "Add a title before saving a note.": "保存备忘前请先填写标题。",
  "Paste a PoE.ninja character URL first.": "请先粘贴 PoE.ninja 角色链接。",
  "Importing PoE.ninja character snapshot...": "正在导入 PoE.ninja 角色快照...",
  "Paste a PoB export code or readable build text first.": "请先粘贴 PoB 导出代码或可读的角色配置文本。",
  "Importing local PoB/build snapshot...": "正在导入本地 PoB/角色配置快照...",

  "Unable to save exchange watchlist locally.": "无法在本地保存兑换收藏列表。",
  "Unable to save temple layout locally.": "无法在本地保存神庙布局。",
  "Unable to save notes locally.": "无法在本地保存备忘事项。",

  "Destabilization simulated.": "已模拟不稳定化操作。",
  "No valid destabilization targets.": "没有有效的不稳定化目标。",
  "Destabilization undone.": "已撤销不稳定化操作。",
  "Price check failed": "估价失败",
  "No matched listings found": "未找到匹配的挂单",
  "Matched 0 listings": "匹配到 0 条挂单",
  "Exchange cache is idle.": "兑换数据缓存处于空闲状态。",
  "Exchange cache is loading.": "正在加载兑换数据缓存。",
  "Loading cached exchange overview": "正在加载缓存的兑换概览",
  "Checking matched listings...": "正在检查匹配的挂单...",
  "Routing exchange-style item into the cached category overview...": "正在将兑换类物品转入缓存的类别概览...",

  
};

const ATTRIBUTES: Record<string, string> = {


};

function translateString(value: string): string {
  const trimmed = value.trim();
  const translated = TEXT[trimmed];
  if (translated) return value.replace(trimmed, translated);

  let next = value;
  // Translate known UI status templates while preserving inserted game/data values.
  next = next.replace(/Loading cached exchange overview for (.+)\.\.\./g, "正在加载 $1 的缓存兑换概览...");
  next = next.replace(/Applying (.+) profile\.\.\./g, "正在应用$1配置...");
  next = next.replace(/Imported (.+) snapshot\./g, "已导入$1快照。");
  next = next.replace(/Imported (.+) profile\./g, "已导入$1配置。");
  next = next.replace(/Loaded (\d+) more listings/g, "已加载 $1 条更多挂单");
  next = next.replace(/Trade league set to (.+)/g, "交易赛季已设置为 $1");
  next = next.replace(/click passthrough failed:/g, "鼠标点击穿透失败：");
  next = next.replace(/Cached (.+) overview synced for (.+)\./g, "已同步$1概览，物品：$2。");
  next = next.replace(/Cached (.+) overview loaded\. (.+) was not found in the current snapshot\./g, "已加载$1概览。当前快照中未找到$2。");
  next = next.replace(/(.+) does not currently expose a live PoE\.ninja PoE2 exchange feed\./g, "$1目前没有可用的 PoE.ninja PoE2 兑换数据源。");
  next = next.replace(/unknown exchange category: (.+)/g, "未知兑换类别：$1");
  next = next.replace(/Prices in (.+) equivalent/g, "以$1计价");
  next = next.replace(/Loading (.+) overview\.\.\./g, "正在加载$1概览...");
  next = next.replace(/Refreshing trade search for (\d+) hard filters? \((\d+) selected\)\.\.\./g, "正在刷新交易搜索：$1 个强制条件（已选择 $2 个）...");
  next = next.replace(/Refreshing trade search without selected filters\.\.\./g, "正在刷新交易搜索（未选择筛选条件）...");
  next = next.replace(/Using locally filtered listings for (\d+) selected filters? \((\d+) hard\)\.\.\./g, "正在使用本地筛选结果：已选 $1 项（其中 $2 项为强制条件）...");
  next = next.replace(/Copied (.+)/g, "已复制：$1");
  next = next.replace(/Saved (.+)/g, "已保存：$1");
  next = next.replace(/Removed (.+) from Favorites\./g, "已从收藏中移除：$1。");
  next = next.replace(/Last updated at /g, "最近更新于 ");
  next = next.replace(/\b(\d+) pinned note(s)?\b/g, "$1 条置顶备忘");
  return next;
}

function translateTree(root: ParentNode): void {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const nodes: Text[] = [];
  while (walker.nextNode()) {
    const node = walker.currentNode as Text;
    if (!node.parentElement?.closest("script,style,code,pre,kbd")) nodes.push(node);
  }
  for (const node of nodes) {
    if (node.nodeValue) {
      const translated = translateString(node.nodeValue);
      if (translated !== node.nodeValue) node.nodeValue = translated;
    }
  }

  if (root instanceof Element) {
    const elements = [root, ...Array.from(root.querySelectorAll("*"))];
    for (const element of elements) {
      for (const attr of ["placeholder", "title", "aria-label"]) {
        const value = element.getAttribute(attr);
        if (value) {
          const translated = translateString(value);
          if (translated !== value) element.setAttribute(attr, translated);
        }
      }
    }
  }
}

export function installChineseUi(root: HTMLElement): void {
  document.documentElement.lang = "zh-CN";
  translateTree(root);
  const observer = new MutationObserver((records) => {
    for (const record of records) {
      if (record.type === "characterData" && record.target instanceof Text) {
        const value = record.target.nodeValue;
        if (value) {
          const translated = translateString(value);
          if (translated !== value) record.target.nodeValue = translated;
        }
      }
      for (const node of Array.from(record.addedNodes)) {
        if (node instanceof Element) translateTree(node);
        else if (node instanceof Text && node.nodeValue) {
          const translated = translateString(node.nodeValue);
          if (translated !== node.nodeValue) node.nodeValue = translated;
        }
      }
      if (record.type === "attributes" && record.target instanceof Element) {
        const attr = record.attributeName;
        if (attr && ["placeholder", "title", "aria-label"].includes(attr)) {
          const value = record.target.getAttribute(attr);
          if (value) {
            const translated = translateString(value);
            if (translated !== value) record.target.setAttribute(attr, translated);
          }
        }
      }
    }
  });
  observer.observe(root, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["placeholder", "title", "aria-label"] });
}
