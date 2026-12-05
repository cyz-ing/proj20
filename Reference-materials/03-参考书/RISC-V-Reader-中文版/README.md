# RISC-V Reader 中文版（参考资料留存）

赛题参考资料写的是“**RISC-V Reader 中文版**”。本目录保存作者官网提供的权威中文版 PDF，以及该书的版本与译者信息。

| 文件 | 大小 | 说明 |
|---|---|---|
| [`RISC-V-Reader-Chinese-v1.pdf`](RISC-V-Reader-Chinese-v1.pdf) | 15.3 MB（15,057,239 B） | 作者官网 “Official Translations → Chinese” 提供的**中文版 v1.0** 全文 PDF |
| [`riscvbook-中文版官方页.html`](riscvbook-中文版官方页.html) | 0.9 KB | 官网中文版落地页快照（留证） |
| [`ysyx-riscv-reader-译者与勘误.html`](ysyx-riscv-reader-译者与勘误.html) | 27.2 KB | 《一生一芯》站点的译者、版本与勘误说明页（留证） |

## 版本与出处

- **官方下载地址**：`http://riscvbook.com/chinese/RISC-V-Reader-Chinese-v1.pdf`
  （落地页 `http://www.riscvbook.com/chinese/`，页面原文：“**Version 1.0 of the Chinese translation of The RISC-V Reader is available!**”）
- **翻译团队**：中科院计算所团队；译者 **勾凌睿、陈璐、刘志刚**，审校 **余子濠、包云岗**（见同目录译者说明页）。
- **翻译仓库**：`https://github.com/Lingrui98/RISC-V-book`（默认分支 `release`，许可 CC BY-NC-SA 3.0），
  已一并克隆到 [`../RISC-V-book-翻译仓库/`](../RISC-V-book-翻译仓库/)。该仓库说明“新版翻译现已出炉”，
  本身只保留较早的一版（`rvbook-v2.pdf`，10,575 KB 版本）。课程讲义 `lecs-preview.md` 中提到的
  “RISC-V-Reader-Chinese-v2p1-中文”即为这一类更新版本文档。

## 未获取的部分（如实记录）

- **第 2 版中文**（2023-12 出版，改名《RISC-V 开放架构设计之道》，电子工业出版社；由
  CRVA / 中国开放指令生态联盟免费发布，PDF `https://crva.ict.ac.cn/wjxz/202311/P020231213600105558154.pdf`）：
  抓取时 `crva.ict.ac.cn` 在该网络环境**域名无法解析（DNS 失败）**，因此**未能下载**。
  需要时请在可访问该域名的网络中补齐，并按上表格式追加一行。

## 与赛题的关系

赛题硬性要求“硬件环境是 **RISC-V 64**，在 **QEMU** 模拟器上运行”。本书是理解 RISC-V 指令集与
特权架构（第 10 章 RV32/64 特权架构）的入门读物，配合 [01-参考基线](../../01-参考基线/) 的
`tg-rcore-tutorial` 源码阅读，可补齐硬件侧背景。

## 版权

版权归原作者 David Patterson & Andrew Waterman 及译者所有；本目录仅作学习参考，不随作品再分发。
