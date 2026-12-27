# MHGU SkipWait

MHGU-v1.4的 Forge 插件：任务完成后，「＋」菜单中原本的「放弃任务」变为「立即返回村庄」，选中后跳过结算等待。

本插件适用于MHGURecomp，其他平台未测试。
联机暂未测试。

基于原跳过结算金手指的逻辑实现。

## 功能

- 任务完成后，原生「＋」暂停菜单里变灰的「放弃任务」一行变成「立即返回村庄」，并且可选
- 行标签按游戏语言选择（日 / 英 / 法 / 西 / 德 / 意 / 韩 / 繁中 / 简中），由游戏自己的字体绘制

## 实现（MHGU 1.4.0；偏移相对 main text 基址 = recomp 地址 − 0x200000；2 个 hook）

| 偏移 | 说明 |
| --- | --- |
| `0x678e80` | 13 项「＋」菜单的行重建方法（vtable 槽 0x94，`f_878e80`）。调完原版后：最后一行的 flags 低字节为 0（原版在任务完成后把它置灰）就改成 1，并把文本换成上面的标签 |
| `0x677ee0` | 选中行分发（vtable 槽 0x68，`f_877ee0`）。`[menu+0x4c] == 12` 且该行文本是我们的标签时：清零等待计数、返回 4；否则走原版分发 |
| `0x188ca48` | sGameControl 指针（语言索引字节 `+0xa5`） |
| `0x2126498` | 等待/阶段管理器单例：`mgr = *(base+0x2126498)`，`stage = *(mgr+0x3830)`，`*(u16*)(stage+0xBC) = 0`（与金手指 L+R+→ 相同） |

- 「放弃任务」= 13 项菜单的**最后一行**（index 12；行数组在 `menu+0xa8`，行结构 `{u32 flags; const char *text}`）。
- 原版 `vtable[0x90]`（`f_8785f0`）返回行 flags 字节，是能否确认的判据；flags = 1 即可选中。

## 构建

需要 Rust nightly（`rust-toolchain.toml` 已指定）和 `cargo-mhgu-forge`（提供 `cargo forge` 命令）。

```sh
cargo forge build --release
```

生成的 `mhgu_skip_wait.nro` 放到 `<模组>/romfs/nativeNX/plugins/` 下，由 Forge 加载。

