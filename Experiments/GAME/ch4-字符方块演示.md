# ch4 最小用户态演示（字符方块）

## 运行
```bash
cd ~/proj20-game/Reference-materials/01-*/tg-rcore-tutorial/tg-rcore-tutorial-ch4
TG_USER_DIR=~/proj20-game/Experiments/GAME/user cargo run
```

- `A` 左移一格，`D` 右移一格，`Q` 退出（退出时清屏，QEMU 退出后终端恢复正常）。
- 不按键时 `counter` 持续增长，方块不动。
- 若窗口卡住，按 `Ctrl + A` 再按 `X` 强制退出 QEMU。

## 内核改动
1. `tg-rcore-tutorial-ch4/src/main.rs`：新增 `read` 系统调用。
   - 非阻塞：无输入返回 `-2`（EAGAIN），不阻塞计时。
   - 用户缓冲区经 `address_space.translate::<u8>(VAddr::new(buf), build_flags("U_WV"))` 检查 U/W/V，非法地址返回 `-1`。
2. `tg-rcore-tutorial-sbi/src/msbi.rs`：`console_getchar` 由忙等改为非阻塞，无字符按 legacy SBI 约定返回 `-1`。

## 用户程序
- `Experiments/GAME/user/`：团队 `tg-user-0.4.10` 的副本，新增 `src/bin/ch4_game_demo.rs`，`Cargo.toml` 加 `[[bin]]`，`cases.toml` 的 `[ch4]` 只留该程序。
- 用 `TG_USER_DIR` 指向该目录构建，团队原始 crate 和官方用例不受影响。

## 自测（脚本化输入，非交互终端）
| 场景 | 结果 | 日志 |
|---|---|---|
| 6 秒不按键 | 47 帧，counter 26386 → 28287，pos 不变 | `runs/20261207-demo/idle.log` |
| 按 D、D、A 后 Q | pos 12 → 14 → 13，退出码 0 | `runs/20261207-demo/keys.log` |

## 命令行复现自测
```bash
cd ~/proj20-game/Reference-materials/01-*/tg-rcore-tutorial/tg-rcore-tutorial-ch4
export TG_USER_DIR=~/proj20-game/Experiments/GAME/user
(sleep 6; printf 'q') | timeout 40 cargo run
```
