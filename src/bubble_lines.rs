use crate::bubble::BubbleKind;

pub const LINES: &[(BubbleKind, &str)] = &[
    (BubbleKind::Walk, "巡逻队长\n出发！"),
    (BubbleKind::Walk, "让一让，\n大尾巴要过啦！"),
    (BubbleKind::Poke, "？"),
    (BubbleKind::Poke, "嗯？叫我呀？"),
    (BubbleKind::Poke, "谁碰我鼻尖啦"),
    (BubbleKind::Poke, "咦，什么东西？"),
    (BubbleKind::Guard, "挡住啦！"),
    (BubbleKind::Guard, "抓到你的手啦"),
    (BubbleKind::Guard, "这次有防备"),
    (BubbleKind::Flirty, "♪"),
    (BubbleKind::Flirty, "尾巴借你暖手，\n限时三秒"),
    (BubbleKind::Flirty, "今天的栗宝\n也有点想你"),
    (BubbleKind::Cheeky, "……"),
    (BubbleKind::Cheeky, "你忙你的，\n我监督零食"),
    (BubbleKind::Cheeky, "我没偷懒，\n我在孵灵感"),
    (BubbleKind::Angry, "！"),
    (BubbleKind::Angry, "双爪警告！"),
    (BubbleKind::Angry, "看我超凶的！"),
    (BubbleKind::Angry, "我要变大啦！"),
    (BubbleKind::Drag, "爪子悬空啦！"),
    (BubbleKind::Drag, "围巾要松了！"),
    (BubbleKind::Drag, "顺路去趟竹林？"),
    (BubbleKind::Fall, "尾巴！快开伞！"),
    (BubbleKind::Fall, "落地算我赢！"),
    (BubbleKind::Sleep, "Zzz"),
    (BubbleKind::Sleep, "梦里有竹笋"),
    (BubbleKind::Sleep, "尾巴盖好，\n开始冬眠"),
    (BubbleKind::Dead, "×_×"),
    (BubbleKind::Dead, "急救请用苹果"),
    (BubbleKind::Dead, "栗宝倒了，\n赔两颗栗子"),
    (BubbleKind::Night, "都这么晚啦，\n一起打个盹？"),
    (BubbleKind::Night, "灯还亮着，\n你也睡不着吗？"),
    (BubbleKind::Update, "有新版啦！\n右键「更多」查看"),
    (BubbleKind::Onboard, "我是栗宝！\n按住脑袋摸摸我"),
    (BubbleKind::Onboard, "右键选「逗它玩」\n一起追光标！"),
    (BubbleKind::Idle, "这里适合晒尾巴"),
    (BubbleKind::Idle, "咦，谁动了\n我的小苹果？"),
    (BubbleKind::Idle, "今天的巡逻路线\n由尾巴决定"),
    (BubbleKind::Idle, "我数过了，\n尾巴上的圈都在"),
    (BubbleKind::Pet, "唔……就这儿"),
    (BubbleKind::Pet, "耳朵后面也要"),
    (BubbleKind::Pet, "就这样，别停呀"),
    (BubbleKind::Pet, "手心暖暖的"),
    (BubbleKind::Play, "小箭头，别跑！"),
    (BubbleKind::Play, "这次肯定扑中"),
    (BubbleKind::Play, "尾巴都跑直了！"),
    (BubbleKind::Act, "击个掌？"),
    (BubbleKind::Act, "看我的肉垫！"),
    (BubbleKind::Act, "这边这边！"),
    (BubbleKind::Flatten, "摊成一张\n小熊猫饼"),
    (BubbleKind::Flatten, "暂时借地趴趴"),
    (BubbleKind::Prank, "小箭头，击个掌！"),
    (BubbleKind::Prank, "我替你看着它"),
    (BubbleKind::Prank, "你回来啦？"),
    (BubbleKind::EnvCpu, "电脑好热，\n栗子要烤熟了"),
    (BubbleKind::EnvBattery, "电量快见底啦，\n找找充电线？"),
    (BubbleKind::EnvTired, "起来伸个懒腰，\n我陪你呀"),
    (BubbleKind::Perch, "窗沿正好\n搁下巴"),
    (BubbleKind::Perch, "这里视野真好"),
    (BubbleKind::Perch, "楼上风大，\n围巾系紧！"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn all_kinds() -> [BubbleKind; 23] {
        [
            BubbleKind::Walk,
            BubbleKind::Poke,
            BubbleKind::Guard,
            BubbleKind::Flirty,
            BubbleKind::Cheeky,
            BubbleKind::Angry,
            BubbleKind::Drag,
            BubbleKind::Fall,
            BubbleKind::Sleep,
            BubbleKind::Dead,
            BubbleKind::Night,
            BubbleKind::Onboard,
            BubbleKind::Update,
            BubbleKind::Idle,
            BubbleKind::Pet,
            BubbleKind::Play,
            BubbleKind::Act,
            BubbleKind::Flatten,
            BubbleKind::Prank,
            BubbleKind::EnvCpu,
            BubbleKind::EnvBattery,
            BubbleKind::EnvTired,
            BubbleKind::Perch,
        ]
    }

    #[test]
    fn every_event_has_a_line() {
        for kind in all_kinds() {
            assert!(
                LINES.iter().any(|(candidate, _)| *candidate == kind),
                "missing {kind:?}"
            );
        }
    }
}
