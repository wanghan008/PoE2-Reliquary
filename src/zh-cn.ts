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
  "checked": "已勾选", "Campaign": "剧情", "LIST": "清单",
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
};

const ATTRIBUTES: Record<string, string> = {
  "PoE.ninja character URL": "PoE.ninja 角色链接",
  "PoB export code or readable build text": "PoB 导出代码或可读的角色配置文本",
  "Search exchange items": "搜索兑换物品",
  "Enable Discord Rich Presence": "启用 Discord 游戏状态显示",
  "Mark note complete": "标记备忘事项为完成",
  "Clickable item specifications": "可点击的物品属性",
};

function translateString(value: string): string {
  const trimmed = value.trim();
  const translated = TEXT[trimmed];
  if (translated) return value.replace(trimmed, translated);

  let next = value;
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
