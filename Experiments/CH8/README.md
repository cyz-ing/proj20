# CH8 mutex 与 semaphore 死锁检测

## 实现

`enable_deadlock_detect` 接受 `0` 或 `1`，默认关闭，按进程生效。两个同步原语各自维护可用数量、线程持有量和等待请求。启用后，在请求进入等待队列前尝试找出可依次完成的线程。如果请求线程无法继续，返回 `-0xDEAD`。

即使检测关闭，内核仍记录持有量和等待状态，便于之后启用检测。资源转交时，被唤醒线程接收该资源并从原系统调用返回成功。线程退出时清理检测记录，释放它仍持有的 mutex。semaphore 仍允许线程发布自己未持有的许可，零初值、无持有者的信号量可以等候外部通知。检测范围是各类同步原语内部的资源依赖。

基线为 `tg-rcore-tutorial` 的 `d6330a6db1f81c8c1cfba5ec3db9923199398f24`。 [CH8 练习说明](../../Reference-materials/01-参考基线/tg-rcore-tutorial/tg-rcore-tutorial-ch8/exercise.md)

## 源码副本

[src](src/) 保存了当前项目版本的相关 crate 源码，目录按 crate 名称保留。此处是源码快照，构建配置和其余依赖由复跑时的固定基线提供。运行本目录的 verify.sh 时，CH8 测试使用本目录的源码副本，verify-base.sh 仍从指定的项目源码运行 CH1–CH7 回归。

- [死锁检测与资源状态](src/tg-rcore-tutorial-ch8/src/deadlock.rs)
- [同步系统调用](src/tg-rcore-tutorial-ch8/src/main.rs)
- [线程退出与资源释放](src/tg-rcore-tutorial-ch8/src/processor.rs)

## 复跑

启动 Docker 的 Linux 容器引擎，在仓库根目录执行。第一条 `docker run` 验证 CH8，第二条运行 CH1–CH7 的基础测试。

```powershell
docker build -t proj20-riscv64:latest Environment-deployment/RISC-V64
docker build --build-arg RISCV_IMAGE=proj20-riscv64:latest -t proj20-ch8-verification:local Environment-deployment/Verification
$baseline = (Resolve-Path 'Reference-materials/01-参考基线/tg-rcore-tutorial').Path
$results = (Resolve-Path 'Experiments/CH8').Path
$mountSource = "type=bind,source=$baseline,target=/changes,readonly"
$mountResults = "type=bind,source=$results,target=/results"
docker run --rm --mount $mountSource --mount $mountResults proj20-ch8-verification:local bash /results/verify.sh
docker run --rm --mount $mountSource --mount $mountResults proj20-ch8-verification:local bash /results/verify-base.sh
```

## 验收结果

- **CH8 官方练习 25/25**，包含 mutex 重复加锁、semaphore 死锁和 semaphore 安全序列三个练习。 [exercise.log](exercise.log)
- **CH8 基础回归 22/22**，包含线程、管道和同步原语。 [base.log](base.log)
- **检测算法专项 3/3**，覆盖两线程环路、资源移交、多许可安全序列和零初值信号量。 [detection.log](detection.log)
- **CH1–CH7 基础回归全部通过**。CH1 成功启动，CH2 至 CH7 分别为 5/5、4/4、6/6、14/14、15/15、18/18。 [CH1](ch1-base.log) · [CH2](ch2-base.log) · [CH3](ch3-base.log) · [CH4](ch4-base.log) · [CH5](ch5-base.log) · [CH6](ch6-base.log) · [CH7](ch7-base.log)
