# HANDOFF

更新于 2026-11-30。**v1.0.1**（tag `v1.0.1`，已推）：v1.0.0 完全体之后的第一个维护版。站主的需求原件在站主桌面（`【engine-pdf v1.0.1：工具结果里提示模型换用 pdf_ocr / pdf_mathpix】`），本机 Claude 在 Peck 的会话里直接改（总仓库 `decisions/0009`）。Peck 1.4.1、Pomelo 1.2.2 已改钉、装了正式版（同一个会话，站主让这边直接改 Pomelo）。

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App（Pith、Pomelo、Peck；直接、间接用到和正在接的都算），动之前必读 App 的 `CLAUDE.md`、照它的规矩做；App 没在做新版时改钉、改接口算补丁号，照 App 的规矩装正式版。改已有接口不用再先问，同一轮把用到它的引擎和 App 都改好（在 App 的会话里改照旧先问）。所有引用统一钉最新 tag，用法的差别写进文档。v1.0.0 只是完全体的标志，不冻结。

## 这一版

接口变化见 `CHANGELOG.md`「v1.0.1」，判断见 `docs/design.md` §2.4。

- **工具结果提示换用 `pdf_ocr` / `pdf_mathpix`**：文字层少于 500 字、页图上文字层框外像字的小块占整页 2.5% 以上的页（盖了声明的扫描页），`pdf_read` 提示、`pdf_find` 列出；本机识别最低一档置信度的行占 15% 以上的页，`pdf_read`、`pdf_ocr`、`pdf_find` 提示。只加一句话和 data 里的 `note` / `notes`，不改分类、不自动识别、不自动花钱。门槛站主 11-30 在提问里定。工具说明没改（结果自己说清换哪个工具）。
- **文档精简**：`docs/design.md` 去掉三家的旧实现和迁移计划、Peck 的旧调用示例、各版的过程，按能力重排（669 → 526 行），补上两种提示；`ROADMAP.md` 去掉各版的 Phase 表和审核经过，只留版本表、三家接入、维护规矩、已知局限、验收清单；`toolkit.md`、`README.md` 跟着改，引用的节号全部对上。
- **代码清理**（行为不变，一个只读子代理列清单、本机 Claude 逐条核对后改）：页码越界检查（9 处）、页码列表、矩形检查、CoreGraphics 框的换算各只留一份（`pages::check`、`pages::list`、`sys/geometry.rs`）；转格式重试的等待改用 Mathpix 轮询的 `pause`；非 macOS 的占位统一成 `match … {}`（编译期就证明走不到）；`pdf_read` 的逐页排版抽成函数；Web 的坐标换算、盖在页上的层合成一份（`web/src/geometry.ts`）；注释里过时的版本号去掉；`make_scan` 不再截断带点的文件名。没动的：链接和目录取目标的两份读法（在 unsafe 里，差一处走不到的边界）、`scan_find` 的长分支（要带五六个闭包搬）、样本生成器里手写的位图、公开但仓库里没人用的接口（`Render::gray`、`Submitted::pdf_id` 等，App 可能在用）。

## 验证

- `./scripts/check.sh`：通过（三种配置的测试和 Clippy、Web 10 项）。新测试：仿 JSTOR 的扫描页（一张满是「字」的图上盖一行声明）`pdf_read` 标 `hidden_text`、只有声明的页不标、`pdf_find` 附 `notes.hidden_text`、样本文字页不提示；`glyph_ink` 只数文字层外的小块；`uncertain` 的 15% 门槛和 0.5 一档不算低。
- **盖字的扫描页**（命令行，release）：`local/scans` 的 7 份真实扫描页各盖两行 JSTOR 声明（`local/runs/v1.0.1/overlay/`），7 份都提示；真实论文和样本 881 页（28 份 Zotero 副本、`local/pdf` 9 份、样本）只提示 Pargent 第 31 页（满是字的清单图，提示对它也成立）。84 页杂志全文查找 3.8 秒，和以前一样。
- **识别不准**：20 页真实论文按 2400、900、600 像素做成扫描件（`local/runs/v1.0.1/conf/`），`pdf_ocr` 的提示落在 600 像素的中文页和 900 像素里漏字 15%、53% 的两页上，2400 像素的清晰扫描一页不报。
- 没真跑 Mathpix（这版不花钱）。

`local/runs/v1.0.1/` 里的仿扫描件和核对数据随发版清理（`clean.sh --release`）进了废纸篓，结论都在上面和 design §8。

## 已知问题

没有新的。已知局限见 `ROADMAP.md`「已知局限」。

## 下一步

- Pith 还钉 `v1.0.0`：升的时候只改 tag，不用改代码（`CHANGELOG.md`「v1.0.1」「App 升级要改的」）。Peck 1.4.1、Pomelo 1.2.2 改钉后全量测试都过（Peck 391 个、Pomelo 710 个），Pomelo 做了升级测试。
- 之后只在使用中维护：修 Bug 升补丁号，App 要新东西时照 `CLAUDE.md`「三」，改已有接口先问站主。

## Mathpix 真跑

凭据在站主的 Key 文件夹（`mathpix`，两行：App ID、App Key），读进环境变量 `MATHPIX_APP_ID` / `MATHPIX_APP_KEY` 交给测试，不打印。只对样本真跑，照 `CLAUDE.md`「五」「花钱的规矩」（真花的钱记进共用账本）。

```bash
cargo test --features samples --test mathpix_live live_mathpix_mixed_page_8 -- --ignored --exact --nocapture
```
