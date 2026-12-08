# 归档日志（evidence）

这里只放**交付要看的**几份日志，原始目录 `../runs/` 保留全部记录。两份都已被 Git 跟踪。

| 文件 | 内容 | 来源 |
|---|---|---|
| `01-demo.log` | 演示模式：消 4 行 `score=800 lines=94 drop=100ms`，随后 `GAME OVER` | `runs/20261208-game/demo.log` |
| `02-game-unit-tests.txt` | 规则单元测试 `11 passed; 0 failed` | `cargo test` 输出 |
| `03-ch4-base.log` | ch4 基础回归 `Test PASSED: 6/6` | `runs/20261208-ch4b/base.log` |
| `04-ch4-exercise.log` | ch4 练习回归 `Test PASSED: 16/16` | `runs/20261208-ch4b/exercise.log` |
| `05-ch4-reclaim.log` | 回收专项 `CH4-B release, rollback and remap passed` | `runs/20261208-ch4b/reclaim.log` |
| `06-verify-exit.txt` | `verify.sh` 实际退出码 | 本次回归运行 |

复现命令：

```bash
cd ~/proj20-game
bash Experiments/GAME/scripts/run.sh              # 游戏
cd Experiments/GAME/tetris && cargo test          # 规则测试
cd ~/proj20-game
bash Experiments/CH4-B/verify.sh                  # 官方回归（需 /baseline /changes /results 就位）
```

核对是否漏交：

```bash
cd ~/proj20-game && git ls-files Experiments/GAME/evidence
```
