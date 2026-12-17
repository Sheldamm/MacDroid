//! Simplified Chinese for Shell Bot: what it says, its menu, its shelf, the
//! reminders and the settings window.
//!
//! English is the source text. `t("Good morning!")` gives the Chinese line when
//! Chinese is on, and the English text otherwise (also for text with no
//! translation yet). `f` does the same for text with `{named}` gaps.
//! Chinese is on when the `language` setting is "zh", or when it is "auto" (the
//! default) and the system language is Chinese (LANGUAGE, LC_ALL, LC_MESSAGES
//! or LANG starting with "zh").

use std::sync::atomic::{AtomicBool, Ordering};

static ZH: AtomicBool = AtomicBool::new(false);

/// Pick the language from the `language` setting: "auto", "en" or "zh".
pub fn set(setting: &str) {
    let zh = match setting {
        "zh" => true,
        "en" => false,
        _ => system_is_zh(),
    };
    ZH.store(zh, Ordering::Relaxed);
}

pub fn zh() -> bool {
    ZH.load(Ordering::Relaxed)
}

fn system_is_zh() -> bool {
    // the first one that is set wins, as in gettext
    let v = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty())
        .unwrap_or_default();
    v.starts_with("zh")
}

/// The text in the current language.
pub fn t(en: &str) -> &str {
    if zh() {
        zh_for(en).unwrap_or(en)
    } else {
        en
    }
}

/// The text in the current language, with `{key}` gaps filled in.
pub fn f(en: &str, args: &[(&str, &str)]) -> String {
    fill(t(en), args)
}

fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut s = template.to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// The Chinese for an English text, if there is one.
fn zh_for(en: &str) -> Option<&'static str> {
    Some(match en {
        // ---- greetings and what it says
        "Good morning!" => "早上好！",
        "Good afternoon!" => "下午好！",
        "Good evening!" => "晚上好！",
        "Still up? It's late" => "还没睡？已经很晚了",
        "Welcome back!" => "欢迎回来！",
        "It's raining outside" => "外面在下雨",
        "Happy birthday!" => "生日快乐！",
        "Just one more chapter" => "再看一章就好",
        "This book is so good" => "这本书太好看了",
        "A book about robots. Of course" => "一本关于机器人的书，当然啦",
        "Did you see that?" => "你看到了吗？",
        "Seven in a row!" => "连续七个！",
        "Grow, little plant" => "快长大吧，小植物",
        "Plants need water. So do you!" => "植物要喝水，你也要哦！",
        "I drew you something" => "我给你画了点东西",
        "Do you like my drawing?" => "喜欢我的画吗？",
        "Excuse me!" => "不好意思！",
        "Dusty in here" => "这里好多灰",
        "Coffee first, then everything else" => "先喝咖啡，再说别的",
        "Mmm, morning coffee" => "嗯，早晨的咖啡",
        "So many stars tonight" => "今晚星星好多",
        "I made a wish" => "我许了个愿",
        "I have an idea!" => "我有个主意！",
        "Hmm... snacks. That's the idea" => "嗯……零食。这就是我的主意",
        "That tickles!" => "好痒！",
        "Hehe, more please" => "嘿嘿，再来一下",
        "I like you too" => "我也喜欢你",
        "Bzzt… happy beeps" => "哔哔……开心的哔哔声",
        "Aww, thanks" => "哎呀，谢谢",
        "Nice view up here!" => "这上面风景真好！",
        "I can see everything from here" => "从这里什么都看得见",
        "Wheee!" => "呜呼！",
        "Don't close this one, okay?" => "别关这个窗口，好吗？",
        "Whoa!" => "哇啊！",
        "Good luck! I'll go exploring" => "加油！我去探险啦",
        "Back already? Next time, then" => "这么快就回来了？那下次吧",
        "I'm back! I found {name} {emoji}" => "我回来啦！我找到了{name} {emoji}",
        "Ooh, look what I found: {name} {emoji}" => "哇，看我找到了什么：{name} {emoji}",
        "Finders keepers! {name} {emoji}" => "谁捡到就是谁的！{name} {emoji}",
        "{Name} {emoji} for my shelf!" => "{name} {emoji}，放到我的收藏架上！",
        // the first time on its own
        "Hi! I'm {name}" => "嗨！我是 {name}",
        "Rub the pointer over my head to pet me" => "用鼠标在我头上来回蹭，就是在摸我",
        "Right-click me: focus, my shelf, settings" => "右键点我：专注、收藏架、设置",
        "I can climb onto your windows too" => "我还会爬到你的窗口上哦",

        // ---- what it finds
        "a shiny bolt" => "一颗闪亮的螺栓",
        "a paperclip" => "一枚回形针",
        "a smooth pebble" => "一块光滑的鹅卵石",
        "a crunchy leaf" => "一片脆脆的树叶",
        "one sock" => "一只袜子",
        "a feather" => "一根羽毛",
        "an acorn" => "一颗橡果",
        "a tiny battery" => "一节小电池",
        "a cookie" => "一块饼干",
        "a flower" => "一朵花",
        "a balloon" => "一个气球",
        "a puzzle piece" => "一块拼图",
        "a mystery key" => "一把神秘钥匙",
        "a die" => "一颗骰子",
        "a lucky coin" => "一枚幸运硬币",
        "an old floppy disk" => "一张旧软盘",
        "a cassette tape" => "一盘磁带",
        "a seashell" => "一个贝壳",
        "a four-leaf clover" => "一株四叶草",
        "a rubber duck" => "一只小黄鸭",
        "a fallen star" => "一颗掉下来的星星",
        "a little gem" => "一颗小宝石",
        "a toy UFO" => "一个玩具飞碟",
        "a golden egg" => "一颗金蛋",

        // ---- its menu and shelf
        "End focus ({left} min left)" => "结束专注（还剩 {left} 分钟）",
        "Focus for {minutes} minutes" => "专注 {minutes} 分钟",
        "{name}'s shelf" => "{name} 的收藏架",
        "Settings" => "设置",
        "Quit {name}" => "退出 {name}",
        "Hide {name}" => "隐藏 {name}",
        "Back" => "返回",
        "Together" => "在一起",
        "Focus sessions" => "专注次数",
        "Pets" => "摸头次数",
        "Glasses of water" => "喝水杯数",
        "Breaks taken" => "休息次数",
        "{n} of {total} found · more come on walks" => "已找到 {n}/{total} · 散步时会找到更多",
        "{n} of {total} found" => "已找到 {n}/{total}",
        "{n} of {total} found · friends since {since}" => "已找到 {n}/{total} · {since} 起成为朋友",
        "{h} h {m} min" => "{h} 小时 {m} 分钟",
        "{m} min" => "{m} 分钟",

        // ---- its mood, on the Health tab
        "Follow my eyes…" => "跟着我的眼睛转……",
        "Feeling good" => "心情不错",
        "Getting sleepy" => "有点困了",
        "Sleeping" => "睡着了",
        "Busy and hot" => "好忙好热",
        "Low battery…" => "电量低……",
        "Focusing" => "专注中",
        "Enjoying the music" => "正在听音乐",
        "None" => "无",
        "Glasses" => "眼镜",
        "Hat" => "帽子",
        "Phones" => "耳机",
        "Walks: on" => "散步：开",
        "Walks: off" => "散步：关",
        "Its shelf" => "收藏架",
        "Water" => "喝水",
        "glasses today" => "今天喝的杯数",
        "Remind me every" => "提醒间隔",
        "Reminders on" => "提醒：开",
        "Reminders off" => "提醒：关",
        "Next in {m} min · {from}:00–{to}:00" => "{m} 分钟后提醒 · {from}:00–{to}:00",
        "Next in {m} min" => "{m} 分钟后",
        "Eye break" => "眼睛休息",
        "a short eye workout" => "简短的眼部运动",
        "{m}m" => "{m}分",
        "Start now" => "现在开始",
        "+ Glass" => "+ 一杯",
        "Off" => "关",

        // ---- reminders and banners (the walker reads them out too)
        "Stand up" => "起来活动一下",
        "{name} stretches too" => "{name} 也在伸懒腰",
        "{name} made you a party" => "{name} 为你办了个派对",
        "Time for water" => "该喝水了",
        "{n} of {goal} · click to log" => "{n}/{goal} 杯 · 点击记录",
        "Rest your eyes" => "让眼睛休息一下",
        "Follow its eyes, 20 s" => "跟着它的眼睛转，20 秒",
        "Goal reached!" => "目标达成！",
        "Nice!" => "真棒！",
        "{n} of {goal} glasses today" => "今天 {n}/{goal} 杯",
        "Timer" => "计时器",
        "Time's up" => "时间到",
        "Focus done" => "专注完成",
        "Well done!" => "干得好！",
        "1 notification is waiting" => "有 1 条通知在等你",
        "{n} notifications are waiting" => "有 {n} 条通知在等你",
        "Volume" => "音量",
        "Screenshot" => "截图",
        "Saved to Gallery" => "已保存到相册",
        "Connected" => "已连接",
        "No internet" => "没有网络",
        "Dark Mode" => "深色模式",
        "Night Shift" => "夜览",
        "On" => "开",
        "Auto" => "自动",
        "Display" => "显示",
        "Copied" => "已复制",
        "Added to Shelf" => "已放到文件架",
        "{n} files" => "{n} 个文件",

        // ---- the settings window
        "Shell Bot" => "Shell Bot",
        "Island" => "灵动岛",
        "Dynamic Island" => "灵动岛",
        "Show Shell Bot" => "显示 Shell Bot",
        "Show the island" => "显示灵动岛",
        "Turn Shell Bot on or off now" => "立即打开或关闭 Shell Bot",
        "Turn the Dynamic Island on or off now" => "立即打开或关闭灵动岛",
        "Open at login" => "登录时打开",
        "Start automatically when the desktop starts" => "桌面启动时自动运行",
        "Language" => "语言",
        "What Shell Bot says, its menu and this window (reopen this window to see it)" => "Shell Bot 说的话、它的菜单和这个窗口（重新打开本窗口后生效）",
        "Automatic (system language)" => "自动（跟随系统语言）",
        "Appearance" => "外观",
        "When idle, show" => "空闲时显示",
        "What the small pill shows when nothing happens" => "没有动静时，小胶囊里显示什么",
        "The robot" => "机器人",
        "Time and robot" => "时间和机器人",
        "The time" => "时间",
        "Nothing" => "什么都不显示",
        "Notch" => "刘海",
        "Over a maximized or tiled window, the island moves up into the menu bar so it covers no tabs" => "遇到最大化或贴边的窗口时，灵动岛会移到菜单栏里，不挡住标签页",
        "When a window is under it" => "下方有窗口时",
        "Always" => "总是",
        "Never" => "从不",
        "Hide when idle" => "空闲时隐藏",
        "Only appear when something happens" => "只在有动静时出现",
        "Expand media on hover" => "鼠标悬停时展开媒体",
        "Otherwise click the pill to expand" => "否则点击胶囊展开",
        "Its name" => "它的名字",
        "What the robot is called" => "机器人叫什么",
        "What it calls you" => "它怎么称呼你",
        "Used when it says good morning and welcome back" => "说早上好和欢迎回来时会用到",
        "Your name" => "你的名字",
        "Shell Bot in the island" => "灵动岛里的 Shell Bot",
        "A little robot with eyes that blink, look around and react" => "一个会眨眼、东张西望、有反应的小机器人",
        "Eye color" => "眼睛颜色",
        "The color of its eyes" => "它眼睛的颜色",
        "White" => "白色",
        "Blue" => "蓝色",
        "Mint" => "薄荷绿",
        "Green" => "绿色",
        "Purple" => "紫色",
        "Pink" => "粉色",
        "Orange" => "橙色",
        "Yellow" => "黄色",
        "Wears" => "穿戴",
        "Something to put on" => "给它戴点什么",
        "A hat" => "帽子",
        "Headphones" => "耳机",
        "Eyes follow the pointer" => "眼睛跟着鼠标",
        "It looks where the mouse is" => "它会看向鼠标所在的位置",
        "Sleepy at night" => "晚上会困",
        "Drowsy after 22:00 and asleep when nobody is around (move the mouse to wake it)" => "22:00 以后会犯困，没人时会睡着（动一下鼠标就能叫醒它）",
        "Nods along to music" => "跟着音乐点头",
        "Shows in the pill while music plays" => "播放音乐时在胶囊里显示",
        "Dances while music plays" => "播放音乐时跳舞",
        "Reacts to things" => "对事情有反应",
        "Startled by notifications, happy about copies and screenshots" => "收到通知会吓一跳，复制和截图时会开心",
        "Walks along the bottom" => "在屏幕底部散步",
        "Shell Bot also walks along the screen's bottom and hops over the dock. Drag it anywhere; right-click it to hide" => "Shell Bot 还会在屏幕底部散步，跳过 Dock。可以把它拖到任何地方；右键点击可以隐藏",
        "Talks in bubbles" => "用气泡说话",
        "Shell Bot says notifications and reminders in a speech bubble" => "Shell Bot 会用气泡说出通知和提醒",
        "Climbs onto windows" => "爬到窗口上",
        "Now and then it flies up onto a window and walks along its top; it hops off when the window closes" => "它时不时会飞到窗口顶部走一走；窗口关闭时就跳下来",
        "Goes exploring while you focus" => "你专注时它去探险",
        "During a focus session it heads off, and comes back with something it found" => "专注期间它会出门，回来时带着找到的东西",
        "Show" => "显示",
        "Try an expression" => "试试表情",
        "Shell Bot shows it now" => "Shell Bot 会马上演示",
        "Shell Bot shows it, in the island and at the bottom" => "Shell Bot 会在灵动岛和屏幕底部演示",
        "Health" => "健康",
        "Water reminders" => "喝水提醒",
        "Shell Bot gets thirsty: click the reminder when you drink" => "Shell Bot 会口渴：喝水后点击提醒",
        "Remind me to drink every" => "喝水提醒间隔",
        "Between 08:00 and 22:00, until the goal is reached" => "在 08:00 到 22:00 之间，直到达成目标",
        "Glasses a day" => "每天几杯",
        "Your daily goal" => "你的每日目标",
        "Eye break every" => "眼睛休息间隔",
        "Shell Bot shows a 20-second eye workout" => "Shell Bot 会带你做 20 秒的眼部运动",
        "Stand up every" => "起身活动间隔",
        "Shell Bot reminds you to stand up and stretch" => "Shell Bot 会提醒你起来伸展一下",
        "Your birthday" => "你的生日",
        "Month and day, like 03-17: Shell Bot celebrates with you" => "月和日，例如 03-17：Shell Bot 会为你庆祝",
        "Focus session" => "专注时长",
        "Right-click Shell Bot › Focus: it goes exploring until it ends" => "右键点击 Shell Bot › 专注：结束前它会一直在外面探险",
        "Timer tab › Focus: notifications wait until it ends" => "计时器 › 专注：结束前通知会先等着",
        "Reminder sound" => "提醒声音",
        "A soft chime with each reminder" => "每次提醒时轻轻响一声",
        "Activities" => "活动",
        "Now Playing" => "正在播放",
        "Music and videos from Firefox, Brave and other players" => "来自 Firefox、Brave 和其他播放器的音乐和视频",
        "Copied text" => "复制的文字",
        "Show what you copied" => "显示你复制的内容",
        "Screenshots" => "截图",
        "Thumbnail after Ctrl+Shift+3 / 4" => "按 Ctrl+Shift+3 / 4 后显示缩略图",
        "Internet connected or lost" => "网络连上或断开时",
        "Dark Mode, Night Shift and brightness changes" => "深色模式、夜览和亮度变化",
        "Volume changes (if the sound device allows it)" => "音量变化（如果声音设备支持）",
        "Notifications" => "通知",
        "Messages from apps, in place of the corner pop-ups" => "应用的消息，代替角落里的弹窗",
        "Timer and stopwatch in the pill (Ctrl+Alt+I opens the dashboard)" => "胶囊里的计时器和秒表（Ctrl+Alt+I 打开仪表盘）",
        "Restart Shell Bot" => "重启 Shell Bot",
        "Restart Island" => "重启灵动岛",
        "{m} minutes" => "{m} 分钟",
        // expressions to try
        "Say hello" => "打招呼",
        "Birthday party" => "生日派对",
        "Climb onto a window" => "爬到窗口上",
        "Stand-up reminder" => "起身提醒",
        "Being petted" => "被摸头",
        "Sit down" => "坐下",
        "Look at its screen" => "看它的小屏幕",
        "Wipe its face" => "擦擦脸",
        "Happy" => "开心",
        "Giggle" => "咯咯笑",
        "Surprised" => "惊讶",
        "Shy" => "害羞",
        "Dizzy" => "头晕",
        "Proud" => "骄傲",
        "Blink" => "眨眼",
        "Glance" => "瞥一眼",
        "Look around" => "东张西望",
        "Yawn" => "打哈欠",
        "Stretch" => "伸懒腰",
        "Wake up" => "醒来",
        "Sleepy" => "犯困",
        "Asleep" => "睡着",
        "Hot" => "好热",
        "Tired" => "累了",
        "Focus" => "专注",
        "Music" => "音乐",
        "Charged" => "充满电",
        "Water reminder" => "喝水提醒",
        "Umbrella" => "撑伞",
        "Read a book" => "看书",
        "Draw" => "画画",
        "Morning coffee" => "喝咖啡",
        "Keepy-uppy" => "颠球",
        "Water its plant" => "给植物浇水",
        "Whistle" => "吹口哨",
        "Sneeze" => "打喷嚏",
        "Stargaze" => "看星星",
        "Get an idea" => "想到主意",
        "Find something" => "发现东西",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_have_chinese() {
        assert_eq!(zh_for("Good morning!"), Some("早上好！"));
        assert_eq!(zh_for("a rubber duck"), Some("一只小黄鸭"));
        assert_eq!(zh_for("no such line"), None);
    }

    #[test]
    fn gaps_are_filled() {
        assert_eq!(fill("{name} 的收藏架", &[("name", "Shell Bot")]), "Shell Bot 的收藏架");
        assert_eq!(fill("{n}/{goal} 杯", &[("n", "3"), ("goal", "8")]), "3/8 杯");
    }

    #[test]
    fn every_find_has_chinese() {
        for (e, name, _) in crate::buddy::TREASURES {
            assert!(zh_for(name).is_some(), "{e} {name}");
        }
    }

    #[test]
    fn gaps_match_in_both_languages() {
        // the same {gaps} on both sides, apart from {Name}, which is only for English
        let pairs = [
            "End focus ({left} min left)",
            "Focus for {minutes} minutes",
            "{name}'s shelf",
            "{n} of {total} found · friends since {since}",
            "Next in {m} min · {from}:00–{to}:00",
            "I'm back! I found {name} {emoji}",
            "{n} of {goal} · click to log",
        ];
        let gaps = |s: &str| {
            let mut v: Vec<String> = s.split('{').skip(1).filter_map(|p| p.split('}').next()).map(String::from).collect();
            v.sort();
            v
        };
        for en in pairs {
            assert_eq!(gaps(en), gaps(zh_for(en).unwrap()), "{en}");
        }
    }
}
