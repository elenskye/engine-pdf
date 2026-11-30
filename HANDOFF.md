# HANDOFF

更新于 2026-11-30。**v1.0.0 完全体**（tag `v1.0.0`，已推）：Peck 1.4.0、Pith 1.2.1、Pomelo 1.2.1 都钉了它、装了正式版，`ROADMAP.md` 用户验收清单全勾。三个 App 都照工具包接上、删掉了各自的 PDF 实现，开发状态到此结束，之后在使用中维护（不冻结接口，总仓库 `docs/decisions/0015`）。

## 这一版（v1.0.0，跟着 Peck 1.4.0）

本机 Claude 在 Peck 1.4.0 的会话里直接改（总仓库 `decisions/0009`），计划在 Peck 的 `docs/roadmap.md`「Phase」，接口变化见 `CHANGELOG.md`「v1.0.0」：

- **转格式重试一次**：`mathpix::convert` 里 Mathpix 报某种格式转不出来时，隔 `Options::convert_retry_after`（默认 15 秒）只把那几种再交一次；第二次还不行交回第一次的结果，等的时候按停马上停。站主 11-30 看过 Mathpix 后台，转格式不扣费（`decisions/0024`）。
- 改钉 engine-core `v0.5.0`。
- 真跑测试的账记成「engine-pdf（测试）」（以前 App 名是空的）。
- Peck 1.4.0 照工具包接了 8 个只读工具和 Mathpix 两个（不开 `pdfium`）；Peck 旧 `read_pdf` 的对照（`local/runs/v1.0.0/peck-baseline/`）：399 页 398 页逐字一样，不同的那页是旧版给乱码、引擎标没有可用文字并附图。

## 验证

- `./scripts/check.sh`：通过（三种配置的测试和 Clippy、Web 10 项）。新测试：转格式第一次某种格式失败、隔一会儿只再交那一种并换上；第二次还不行交回第一次的、只重试一次；等重试时按停马上停。
- **新旧对照**（v0.10.0 和现在的命令行，release 构建，报告 `local/runs/v1.0.0/regress-*.json`）：v0.7 审核的 37 份 Zotero 论文副本 + `local/pdf`（不读 `Schwab.pdf`）+ `local/scans` + 样本，共 67 份、1246 页、61 次查找（每份第 1 页取一句英文、一串中文），`pdf_info`、`pdf_read`、`pdf_outline`、`pdf_find` 交回的数据在默认配置（Peck）和 `pdfium`（Pith、Pomelo）下都完全一样。
- **编辑和涂黑**（`local/checks/edit-redact/v060_real.rs`，开 `pdfium`，同一批 47 份真实论文和 `local/pdf`）：v0.10.0 和现在逐份结果一样（移动文字 35 份过、删图 5 份过、涂黑 34 份过），产出的 59 个文件逐字节相同。涂黑报错的那 1 份（胡荣那篇知网论文第 2 页）两版都一样：照 `decisions/0018` 的保存前核对没过，引擎报 `RedactionFailed`、不交文件。
- **Mathpix 真跑**：样本第 8 页 1 页 $0.005，结果映射回原第 8 页、行数据对，Mathpix 那边确认删掉了；记进共用账本（这一笔 App 名还是空的，测试已改）。
- **命令行代验**（`ROADMAP.md` 用户验收清单 v0.7.0 那条）：列工具、读中文页、繁体找简体、扫描页本机识别找字、Mathpix 报价、110 页不加 `--yes` 只交回报价和原因（退出码 3，什么都没上传）。
- **三个 App 的正式版代验**（Claude 接管电脑，清单 v0.4.0、v0.8.0、v0.9.0）：Peck 1.4.0 四个场景；Pomelo 1.2.1 五条（扫描件进知识库能搜能引、云端模型看页图、柚子用 `pdf_*`、Pub2MD 原页图和旧版逐像素几乎一样、见字如面导出的链接目录标题都在），① 验出点引用不画那一页、Pomelo 修了重验；Pith 1.2.1 扫描论文第 12 页的引用点回阅读器落在 12 / 15。验收花的 Mathpix 记在共用账本（Peck $0.005、Pomelo $0.05）。

`local/runs/v1.0.0/` 里的对照数据和报告随发版清理（`clean.sh --release`）进了废纸篓，结论都在上面。

## 已知问题

- 不开 `pdfium` 时，连字丢失和偏高的中文框照旧（Peck 不开）。
- 扫描页上盖的字超过 20 个（JSTOR 那种「This content downloaded from…」）时，`read`、`find` 都当文字页、不识别（站主 11-29 定留着）。
- 转格式只在 Mathpix 报「这种格式转不出来」时重试；网络、服务出错不重试（Pomelo 以前自己的重试也管这些，1.2.1 删了）。
- Pith 阅读器里扫描件（没有文字层）的引用只跳到那一页、不亮段。
- Vision 偶尔丢字（样本扫描页把「北面的山脊」读成「北面山脊」），`find` 整句就找不到那一处。
- 进程里第一次用识别模型要等 16–33 秒（系统的，引擎管不了）；查找的缓存只在进程里。
- 少数页涂黑会报 `RedactionFailed`（保存前核对没过、宁可不交）：真实论文里 47 份有 1 份（知网论文第 2 页），App 照错误提示让用户换个范围或整页处理。

## 下一步

- 开发做完了，没有排着的版本。之后只在使用中维护：修 Bug 升补丁号，App 要新东西时照 `CLAUDE.md`「三」，改已有接口先问站主。

## Mathpix 真跑

凭据在站主的 Key 文件夹（`mathpix`，两行：App ID、App Key），读进环境变量 `MATHPIX_APP_ID` / `MATHPIX_APP_KEY` 交给测试，不打印。只对样本真跑，照 `CLAUDE.md`「五」「花钱的规矩」（真花的钱记进共用账本）。

```bash
cargo test --features samples --test mathpix_live live_mathpix_mixed_page_8 -- --ignored --exact --nocapture
```
