# HANDOFF

更新于 2026-12-01。**v1.0.2**（tag `v1.0.2`，**没推**）：碎行的文字层。Pith 1.3.0 真实验收（Pith `docs/decisions/0046`「看到的、没改的」）发现 Notion 导出的 PDF 文字层碎成一两个字一行，站主的需求原件在站主桌面（`Engine PDF Improve.md`）。本机 Claude 在 Pith 的会话里改（总仓库 `decisions/0009`、`0017`），同一轮改钉了 Pith 1.3.1、Pomelo 1.2.3、Peck 1.4.2。

> 准则（2026-12-01，总仓库 `docs/decisions/0017`，见 `CLAUDE.md`「二」「三」）：引擎的会话能直接改用到它的 App（Pith、Pomelo、Peck；直接、间接用到和正在接的都算），动之前必读 App 的 `CLAUDE.md`、照它的规矩做；App 没在做新版时改钉、改接口算补丁号，照 App 的规矩装正式版。所有引用统一钉最新 tag，用法的差别写进文档。

## 这一版

接口变化见 `CHANGELOG.md`「v1.0.2」，判断和实测见 `docs/design.md` §2.4、§6.2、§8「碎行」。

- **怎么认**（`read::fragmented`，只看文字）：有字的行至少 20 行，一两个字母或汉字的碎片行占 30% 以上，且平均每行不到 10 个字。
- **开了 `pdfium`**：取字时换成 PDFium 同一页的字（它按位置连行，同一页是整的；没碎、字数不少于 PDFKit 的 90% 才换），照旧是 `Text`；`find` 用 PDFium 的字和字形框。Pith、Pomelo 开着，所以 Notion 页在这两家直接是整行文字、不用识别。
- **没开 `pdfium` 或换不了**：当扫描页：`NoText { Fragmented, partial }` / `Ocr(why = Fragmented)`；`find` 开着 `ocr` 就识别整页；`pdf_read` 提示用 `pdf_ocr`（`note: "fragmented"`）。Peck 不开 `pdfium`，走这条。
- PDFium 把行尾断词的连字符交成 U+0002：`Pdf::reference` 和查找的 `Layer` 都换回 `-`（`sys/check.rs` 早就这样换）。
- **样本**：`samples::fragmented()`（`FRAGMENTED_TEXT` 24 行）：Helvetica 的字母 t、l 转 0.03 弧度，PDFKit 就切成「ru l / ed t / ha t」，PDFium 读得整、识别认得出。真的 Notion 文件是 Chrome 的 Type3 字体在 PDFKit 里断行，手写的 Type3 字体（翻转的字形矩阵、`d1` 框、空格换字体、标记内容、缩放）都没复现出来，所以用转角度造同样的症状。

## 验证

- `./scripts/check.sh`：通过（三种配置的测试和 Clippy、Web 10 项）。新测试：`read::fragmented` 的单元测试（Notion 样的碎法、两个字一段、19 / 20 行的边界、中文、回归表不算）；样本在 PDFKit 里确实碎了；不开 `pdfium` 时 `NoText(Fragmented)`、带识别整行认对 20 / 24 以上、`pdf_read` 标 `fragmented`；开了时读出原样 24 行；查找跨碎行的整句（开 `pdfium` 来源 `text`、不开来源 `ocr`），框落在第一行。
- **真实文件**（`local/checks/fragmented/run.sh`，两份 Notion 新闻 7 页放在 `local/pdf/notion/`）：开 `pdfium` 7 页都换成整行、和 PDFKit 的字一个不差；不开时 7 页 `NoText(Fragmented)`，识别后和整行字按词比 89%–96%（差在弯引号、破折号、页眉）；命令行 `pdf_find` 两条路都找得到。
- **不误报**：38 份真实论文、杂志、商业报告 903 页（Zotero 副本 28、`local/pdf` 10）开 `pdfium` 读一遍，分类和文字和 v1.0.1 逐字相同（换 U+0002 之后重跑过）。
- 没真跑 Mathpix（这版不花钱）。

## 等站主

1. **push**：engine-pdf `main` 和 tag `v1.0.2` 先推；再推 Pith、Pomelo、Peck。
2. 推了以后（三家的 `HANDOFF.md` 都记着「等推」）：三家把 `Cargo.toml` 的 engine-pdf 改钉 `v1.0.2`、拿掉 `[patch]`，再照各自的规矩装正式版。站主说一声，本机 Claude 来做。

## 已知问题

没有新的。已知局限见 `ROADMAP.md`「已知局限」（新加两条：不开 `pdfium` 时碎行要识别；竖排中文没验过）。

## 下一步

之后只在使用中维护：修 Bug 升补丁号，App 要新东西时照 `CLAUDE.md`「三」。

## Mathpix 真跑

凭据在站主的 Key 文件夹（`mathpix`，两行：App ID、App Key），读进环境变量 `MATHPIX_APP_ID` / `MATHPIX_APP_KEY` 交给测试，不打印。只对样本真跑，照 `CLAUDE.md`「五」「花钱的规矩」（真花的钱记进共用账本）。

```bash
cargo test --features samples --test mathpix_live live_mathpix_mixed_page_8 -- --ignored --exact --nocapture
```
