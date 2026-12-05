use crate::bubble::BubbleKind;
use crate::species::PetKind;

/// Per-pet speech lines. Each pet gets its own voice; the bank filters this
/// table when rendering, so switching pets does not require a restart.
pub const LINES: &[(PetKind, BubbleKind, &str)] = &[
    // ---------------------------------------------------------------- Gum Bot
    (
        PetKind::GumBot,
        BubbleKind::Moonwalk,
        "轮子装反了，\n将就着看",
    ),
    (
        PetKind::GumBot,
        BubbleKind::Moonwalk,
        "本机在倒车，\n请注意",
    ),
    (PetKind::GumBot, BubbleKind::Moonwalk, "倒着走省电"),
    (PetKind::GumBot, BubbleKind::Poke, "别戳屏幕，\n会留指纹"),
    (PetKind::GumBot, BubbleKind::Poke, "本电视没有触屏"),
    (PetKind::GumBot, BubbleKind::Poke, "再戳就蓝屏"),
    (PetKind::GumBot, BubbleKind::Poke, "你按到电源键了"),
    (PetKind::GumBot, BubbleKind::Poke, "？"),
    (PetKind::GumBot, BubbleKind::Poke, "？？？"),
    (PetKind::GumBot, BubbleKind::Flirty, "♪"),
    (PetKind::GumBot, BubbleKind::Flirty, "信号满格，\n心动也是"),
    (
        PetKind::GumBot,
        BubbleKind::Flirty,
        "你离我太近，\n要串台了",
    ),
    (
        PetKind::GumBot,
        BubbleKind::Cheeky,
        "你急了？\n我先缓冲一下",
    ),
    (PetKind::GumBot, BubbleKind::Cheeky, "就这？\n信号都比你稳"),
    (PetKind::GumBot, BubbleKind::Cheeky, "……"),
    (
        PetKind::GumBot,
        BubbleKind::Cheeky,
        "本机已读，\n但不想理你",
    ),
    (
        PetKind::GumBot,
        BubbleKind::Cheeky,
        "你键盘归我了，\n频道也归我",
    ),
    (PetKind::GumBot, BubbleKind::Angry, "！"),
    (PetKind::GumBot, BubbleKind::Angry, "！！！"),
    (PetKind::GumBot, BubbleKind::Angry, "再戳就花屏"),
    (PetKind::GumBot, BubbleKind::Angry, "本电视要罢工了"),
    (PetKind::GumBot, BubbleKind::Drag, "放我下来，\n要掉线了"),
    (PetKind::GumBot, BubbleKind::Drag, "天线！天线！"),
    (PetKind::GumBot, BubbleKind::Drag, "这是绑架一台电视"),
    (PetKind::GumBot, BubbleKind::Fall, "信号中断——"),
    (PetKind::GumBot, BubbleKind::Fall, "本机正在坠落，\n请稍候"),
    (PetKind::GumBot, BubbleKind::Fall, "空中转播三周半"),
    (PetKind::GumBot, BubbleKind::Sleep, "Zzz"),
    (PetKind::GumBot, BubbleKind::Sleep, "待机中，\n别按遥控器"),
    (PetKind::GumBot, BubbleKind::Sleep, "省电模式"),
    (PetKind::GumBot, BubbleKind::Dead, "×_×"),
    (PetKind::GumBot, BubbleKind::Dead, "无信号"),
    (PetKind::GumBot, BubbleKind::Dead, "本机已死，\n有事烧纸"),
    (PetKind::GumBot, BubbleKind::Dead, "信号丢失，\n请拍一拍"),
    (PetKind::GumBot, BubbleKind::Night, "还不睡？\n本机都待机了"),
    (
        PetKind::GumBot,
        BubbleKind::Night,
        "凌晨了，\n电视台都下班了",
    ),
    (PetKind::GumBot, BubbleKind::Night, "熬夜会花屏的"),
    (
        PetKind::GumBot,
        BubbleKind::Onboard,
        "右键有菜单，\n别乱按遥控器",
    ),
    (
        PetKind::GumBot,
        BubbleKind::Onboard,
        "拖我试试，\n天线断了不赔",
    ),
    (
        PetKind::GumBot,
        BubbleKind::Onboard,
        "我是倒着开的，\n望周知",
    ),
    (PetKind::GumBot, BubbleKind::Onboard, "托盘里还有我"),
    (PetKind::GumBot, BubbleKind::Idle, "本机正在缓冲"),
    (PetKind::GumBot, BubbleKind::Idle, "你忙你的，\n我播我的"),
    (PetKind::GumBot, BubbleKind::Idle, "这个频道没人看"),
    (PetKind::GumBot, BubbleKind::Idle, "系统更新中，\n别催"),
    (
        PetKind::GumBot,
        BubbleKind::Idle,
        "你的代码有 bug，\n我看见了",
    ),
    (PetKind::GumBot, BubbleKind::Idle, "已读，\n信号不好"),
    // ---------------------------------------------------------------- Mimic
    (
        PetKind::Mimic,
        BubbleKind::Moonwalk,
        "倒着爬怎么了？\n宝箱也有尊严",
    ),
    (PetKind::Mimic, BubbleKind::Moonwalk, "我这是一路倒过来的"),
    (PetKind::Mimic, BubbleKind::Moonwalk, "看不惯？\n憋着"),
    (PetKind::Mimic, BubbleKind::Poke, "别戳，\n里面真没钱"),
    (PetKind::Mimic, BubbleKind::Poke, "打开可以，\n先投币"),
    (PetKind::Mimic, BubbleKind::Poke, "手感不错吧？\n咬一口五块"),
    (PetKind::Mimic, BubbleKind::Poke, "再碰我就合盖"),
    (PetKind::Mimic, BubbleKind::Poke, "？"),
    (PetKind::Mimic, BubbleKind::Poke, "？？？"),
    (PetKind::Mimic, BubbleKind::Flirty, "♪"),
    (
        PetKind::Mimic,
        BubbleKind::Flirty,
        "确认过眼神，\n是能开箱的人",
    ),
    (PetKind::Mimic, BubbleKind::Flirty, "你再看，\n我就吞了你"),
    (PetKind::Mimic, BubbleKind::Cheeky, "你急了？"),
    (PetKind::Mimic, BubbleKind::Cheeky, "就这？\n我舌头都比你长"),
    (PetKind::Mimic, BubbleKind::Cheeky, "……"),
    (PetKind::Mimic, BubbleKind::Cheeky, "求我啊，\n求我也不开"),
    (
        PetKind::Mimic,
        BubbleKind::Cheeky,
        "我里面真的没有宝藏，\n你再看看",
    ),
    (PetKind::Mimic, BubbleKind::Angry, "！"),
    (PetKind::Mimic, BubbleKind::Angry, "！！！"),
    (PetKind::Mimic, BubbleKind::Angry, "再戳就咬你"),
    (PetKind::Mimic, BubbleKind::Angry, "我牙口很好"),
    (
        PetKind::Mimic,
        BubbleKind::Drag,
        "放我下来！\n里面的东西要掉了",
    ),
    (
        PetKind::Mimic,
        BubbleKind::Drag,
        "绑架一个空箱子，\n你图什么",
    ),
    (PetKind::Mimic, BubbleKind::Drag, "我的锁！我的锁！"),
    (PetKind::Mimic, BubbleKind::Fall, "我飞了——\n箱子也能飞"),
    (PetKind::Mimic, BubbleKind::Fall, "救命——\n我的锁！"),
    (PetKind::Mimic, BubbleKind::Fall, "空投宝箱，\n请查收"),
    (PetKind::Mimic, BubbleKind::Sleep, "Zzz"),
    (PetKind::Mimic, BubbleKind::Sleep, "盖上了，\n晚安"),
    (PetKind::Mimic, BubbleKind::Sleep, "别吵，\n我在装普通箱子"),
    (PetKind::Mimic, BubbleKind::Dead, "×_×"),
    (
        PetKind::Mimic,
        BubbleKind::Dead,
        "我不活了，\n里面的东西归你",
    ),
    (PetKind::Mimic, BubbleKind::Dead, "碰瓷成功，\n赔钱"),
    (PetKind::Mimic, BubbleKind::Dead, "本箱已空"),
    (PetKind::Mimic, BubbleKind::Night, "还不睡？\n宝箱都困了"),
    (
        PetKind::Mimic,
        BubbleKind::Night,
        "再熬就秃了，\n虽然我没头发",
    ),
    (PetKind::Mimic, BubbleKind::Night, "夜深了，\n开箱有惊喜"),
    (
        PetKind::Mimic,
        BubbleKind::Onboard,
        "右键有菜单，\n别乱开箱",
    ),
    (
        PetKind::Mimic,
        BubbleKind::Onboard,
        "拖我试试，\n里面的东西掉出来不赔",
    ),
    (
        PetKind::Mimic,
        BubbleKind::Onboard,
        "我是倒着爬的，\n望周知",
    ),
    (PetKind::Mimic, BubbleKind::Onboard, "托盘里还有我"),
    (PetKind::Mimic, BubbleKind::Idle, "我里面真的没有宝藏"),
    (PetKind::Mimic, BubbleKind::Idle, "已读，\n不回"),
    (
        PetKind::Mimic,
        BubbleKind::Idle,
        "主打一个陪伴，\n顺便看着你的钱包",
    ),
    (PetKind::Mimic, BubbleKind::Idle, "打开看看？\n就一眼"),
    (PetKind::Mimic, BubbleKind::Idle, "今天也是\n守口如瓶的一天"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn all_kinds() -> [BubbleKind; 12] {
        [
            BubbleKind::Moonwalk,
            BubbleKind::Poke,
            BubbleKind::Flirty,
            BubbleKind::Cheeky,
            BubbleKind::Angry,
            BubbleKind::Drag,
            BubbleKind::Fall,
            BubbleKind::Sleep,
            BubbleKind::Dead,
            BubbleKind::Night,
            BubbleKind::Onboard,
            BubbleKind::Idle,
        ]
    }

    #[test]
    fn every_pet_has_lines_for_every_bubble_kind() {
        for pet in [PetKind::GumBot, PetKind::Mimic] {
            for kind in all_kinds() {
                assert!(
                    LINES
                        .iter()
                        .any(|(line_pet, line_kind, _)| *line_pet == pet && *line_kind == kind),
                    "missing {kind:?} lines for {pet:?}"
                );
            }
        }
    }
}
