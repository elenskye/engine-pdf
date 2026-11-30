# ROADMAP

最新 tag 为 **v1.0.0：完全体**（2026-11-30，跟着 Peck 1.4.0 Phase 4 打）。Peck 1.4.0、Pith 1.2.1、Pomelo 1.2.1 都钉了 `v1.0.0`、装了正式版，用户验收清单全勾（2026-11-30）。开发状态到此结束，之后在三个 App 使用中维护（不冻结接口，总仓库 `decisions/0015`）。

分工见 `CLAUDE.md`「二」：Codex 实施每个 Phase，本机 Claude 审核、commit、打 tag。1.0.0 = 完全体：引擎完成 + 三个 App 都接上并通过验收；开发状态到此结束，不冻结接口，之后在三个 App 使用中维护（总仓库 `decisions/0015`）。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 初始化、设计稿、Phase 计划 | engine-pdf | 完成 |
| v0.2.0 | 本机读取：打开、取字、页标签、页图、拆页、分类、取消、样本 | engine-pdf | 完成（tag `v0.2.0`） |
| v0.3.0 | 识别：Vision 本机 OCR、Mathpix | engine-pdf | 完成（tag `v0.3.0`） |
| v0.4.0 | 接 Peck（Peck 1.4.0，照工具包接；brief 的首轮验收在这一版） | Peck 为主 | 完成：引擎改动 tag `v0.4.0`；Peck 1.4.0 钉 `v1.0.0`，正式版已装、验收过（2026-11-30） |
| v0.5.0 | 页面与结构 + 预览级编辑：目录书签、页标签核对、页面管理、照片打包、拼 PDF、标注、表单、密码、PDF.js 编辑套件、试用页 | engine-pdf | 完成（tag `v0.5.2`） |
| v0.6.0 | PDFium 级：可搜索扫描件、移动与删除文字图片、涂黑 | engine-pdf | 完成（tag `v0.6.0`） |
| v0.7.0 | Agent 工具包（清单、调用入口、命令行、接线说明）+ `pdf_find`，钉 engine-core；人用的查找改走 find；开 PDFium 时补连字 | engine-pdf | 完成（tag `v0.7.0`） |
| v0.8.0 | 接 Pomelo（Pomelo 1.2.0）：换掉 Pomelo 的 PDF 代码、扫描件进知识库、检索带页图、柚子用 `pdf_*` 工具、Pub2MD、见字如面拼 PDF | Pomelo 为主，引擎补 `mathpix::convert` 等 | 完成（tag `v0.8.0`）；Pomelo 1.2.1 改钉 `v1.0.0`，正式版验收过（2026-11-30） |
| v0.9.0 | 接 Pith（Pith 1.2.0）：取字、扫描件识别、Mathpix、`pdf_*` 工具、编辑套件进阅读器；引擎补「标注交给 App 存」「跳页亮框」 | Pith 为主 | 完成：引擎改动 tag `v0.9.0`；Pith 1.2.1 改钉 `v1.0.0`，正式版验收过（2026-11-30） |
| v0.10.0 | Pith 1.2.0 第 7 期收尾：`AppMarks` 拉大小、文字标注跨页、文本框在页上写字；`EditorViewer.goToPoint` | Pith 为主 | 完成（tag `v0.10.0`，2026-11-29） |
| v1.0.0 | 完全体：三个 App 钉 v1.0.0，全量回归；转格式失败重试一次；之后只在使用中维护 | Peck 1.4.0 的会话，Pith、Pomelo 各自改钉 | 完成（tag `v1.0.0`，2026-11-30）：三个 App 都钉了、装了正式版、验收过 |

每一版都是「新增功能」：分 Phase，只在最后一个 Phase 收尾时打 tag。App 那边每次接入是它自己的一个版本，程度到时问站主（Pomelo 已定 1.1.0）；引擎为接入补的改动跟着当期版本发。

## 已完成的版本

每版的接口变化见 `CHANGELOG.md`，选型见 `docs/decisions/`。都是 Codex 实施、本机 Claude 用真实文件审核后修正：

- **v0.2.0 本机读取**：审核时修了短文字页丢字、页图改画 CropBox、文件头前杂字节。
- **v0.3.0 识别**：OCR 阅读顺序改成递归切块（四栏杂志不串栏）；Mathpix 响应加上限、流程拆到 `mathpix/job.rs`；真跑两次验页码映射（design §6）。
- **v0.5.0 页面与结构 + 预览级编辑**（tag `v0.5.2`）：写入从 PDFKit 整份重写改成 lopdf 在原对象上写（`decisions/0017`），修好知网论文、带结构树的论文、链接、页标签、表单字典；`sys/objects.rs` 修交叉引用表和缺 `/Length` 的流。
- **v0.6.0 PDFium 级**：PDFium 改为只读，移动、删除、涂黑由 lopdf 只改那几条指令、交文件前核对（`decisions/0019`）；涂黑支持带结构树和知网论文；可搜索副本换页序、合并后识别文字跟着页走。
- **v0.7.0 工具包 + pdf_find**（`decisions/0020`、`0021`，design §9）：5 个 Phase（清单草案和字框实验 → 接 engine-core → 调用入口和命令行 → `pdf_find` → 套件查找和收尾）。审核时用 39 份真实 PDF 独立核对字框（PDFium 取框内文字），改了：扫描件盖了页码、水印的页照样识别；engine-core 软连字符后跟空格被拼词（发 engine-core v0.2.1）；开 PDFium 时补 PDFKit 取丢的连字、收紧偏高的中文行框，查找加内存缓存（`decisions/0022`）；`pdf_edit` 的改动单清单写全每种字段；`pdf_read` 加 `max_images`、越界页直接报错；`pdf_find` 的 Markdown 中文不断行、按词时说明是哪几页；`pdf_objects` 带上文字内容；工具层类型挪到 `engine_pdf::tools` 下。
- **v0.8.0 接 Pomelo**（Pomelo 1.2.0 的 6 个 Phase，本机 Claude 在 Pomelo 的会话里直接改引擎，总仓库 `decisions/0009`）：Mathpix 花钱的规矩和所有 App 共用的账本（后搬进 engine-core v0.4.1 的 `spend`，`decisions/0023`）；`page_box` 把查找的框画到页图上；工具层多导出几个类型；转格式 `mathpix::convert`、Word 按估计页数记账再补、`Submitted::uploaded` 接着跑引擎之前的上传（`decisions/0024`）。Pomelo 里对照 59 份真实 PDF（Phase 1），真跑 Mathpix 13 页（$0.065，记在共用账本）、转格式（Word、PDF、LaTeX、HTML）三十来次，有两次 Mathpix 偶尔报转不出来（Pomelo 那边隔一会儿再要一次）。

## v0.4.0 接 Peck（Peck 1.4.0）+ v1.0.0 完成体（完成）

计划全文在 Peck 的 `docs/roadmap.md`「Phase」（站主看那一份就够，总仓库 `decisions/0009`）；在 Peck 仓库照 Peck 的 `CLAUDE.md` 做，Peck 的会话直接改本引擎、照本仓库的规矩提交和打 tag。v1.0.0 跟着 Peck 1.4.0 在同一轮做完。

站主定的：

- **范围**（2026-11-27 定，11-29 确认不加）：Peck 给模型 `pdf_info`、`pdf_read`、`pdf_render`、`pdf_ocr`、`pdf_find`、`pdf_outline`、`pdf_annotations`、`pdf_fields` 和 `pdf_mathpix_quote`、`pdf_mathpix`，替掉 `read_pdf`、`ocr_pdf`；工具名、说明用引擎原文，不覆盖。改文件的不给、不挂给 CLI、不开 `pdfium`。
- **页图**：`max_images` 按 Peck 的模型窗口填（每 5 万 token 一张）；超出的页引擎写明怎么拿到图。
- **Mathpix** 照花钱的规矩（`decisions/0023`）。真跑：DeepSeek 10 次尝试、Mathpix 一共 $0.05（含本引擎的真跑），记进 Peck 的账本。原定的「改前后各跑一轮 Peck 的评测」去掉（Peck 2026-11-29 定不做评测），对照只比读出来的字和页图。
- **v1.0.0**（2026-11-29、11-30）：1.0 是完全体、不冻结接口，之后在使用中维护；engine-core 不跟着出 1.0，1.x 钉 engine-core 0.5.x（总仓库 `decisions/0015`）。1.0 前只修一条：`mathpix::convert` 转不出来时自己重试一次（转格式不扣费）；盖字的扫描页留作已知问题。Pith、Pomelo 在 `v1.0.0` 推上去后各开一个会话改钉、回归、装正式版；用户验收清单由 Claude 接管电脑代验，站主最后看。

| Peck 的期 | 用到引擎的哪里 | 引擎要做的 |
| --- | --- | --- |
| 1 对照基线 | 旧 `read_pdf` 读 `samples` 和 `local/pdf` 的输出存 `local/runs/v1.0.0/` | 改钉 engine-core `v0.5.0` |
| 2 换读取 | `toolkit_with_mathpix` 的 8 个只读工具（`Files`、`Cancel`、`Progress`、附件）；`web_fetch` 拿到的 PDF 用 `read` | — |
| 3 换 Mathpix | `pdf_mathpix_quote`、`pdf_mathpix`：`prepare` → Peck 的审批卡片 → `approve` + `run`；`Ledger::At` / 共用账本；`FakeTransport::echo()` | — |
| 4 v1.0.0 | — | `convert` 重试一次；只读查三家没有残留的 PDF 实现；全量回归（`check.sh`、`local/checks/`、Mathpix 第 8 页）；代验 v0.7.0；文档定稿、CHANGELOG「v1.0.0」；打 tag `v1.0.0` |
| 5 验收、收尾 | Peck 钉 `v1.0.0`，正式版四个场景 | 用户验收清单 v0.4.0 勾上 |
| 6 完全体 ✓ | Pith 1.2.1、Pomelo 1.2.1 各自的会话改钉 `v1.0.0`（Pomelo 删掉自己的转格式重试），装正式版 | 清单全勾，版本表 v1.0.0 改成完成 |

## v0.8.0 接 Pomelo（Pomelo 1.2.0，完成）

依据 `docs/brief-pomelo.md`（目标、调用点、要注意的事）。在 Pomelo 仓库照 Pomelo 的 `CLAUDE.md` 做；开工时 Pomelo 的会话把下表抄进 Pomelo 的 `docs/roadmap.md`。调用点和换法见 design §4.3。

站主定的：

- **版本**（2026-11-27 ASK）：Pomelo **1.2.0**，分 Phase，只在最后一期装正式版（原定的 1.1.0 已被别的工作用掉）。
- **开 `pdfium`**（2026-11-27）：知识库里丢连字的期刊能搜对、中文框更准；构建脚本加 `PDFIUM_STATIC_LIB_PATH`，打包、签名、`THIRD_PARTY` 通知跟着改（+7.3 MiB）。
- **柚子直接用引擎的 `pdf_*` 工具**（2026-11-27）：给只读的 `pdf_info`、`pdf_read`、`pdf_render`、`pdf_find`、`pdf_outline`；`pdf_ocr` 不给（入库时扫描件已经识别过）；改文件的先不给；`pdf_mathpix_quote`、`pdf_mathpix` 给，识别每次确认（第几页、预计费用），费用记进 Pomelo 现有的账（2026-11-28 ASK）。工具名不改，改说明、默认值、上限、确认方式用按工具名的覆盖；模型读引擎交回的 Markdown，Pomelo 要别的样子在自己这边转。以后接别的引擎照这个办法，慢慢替掉 Pomelo 的原生工具。
- **扫描件默认在本机识别，库里已有的扫描件升级后也自动补**（2026-11-25）：后台一份一份做。
- **检索命中 PDF（含扫描件）的段落带那一页的页图**（2026-11-25），给能看图的云端模型；「发给云端」关掉的来源、本地模型、原文件找不到或改过的只给文字；`view=look` 照旧。
- 页码一律用原文件的物理页码，页标签另给；存库、引用、回跳都用物理页码。

| Phase | 做什么 | 做完的样子 |
| --- | --- | --- |
| 1 换底层（行为不变） | 先用旧实现跑对照、记下结果：知识库分段逐字、原页图宽高（±1px，CropBox 和 MediaBox 不同的文件除外）、见字如面导出的页数、链接、目录、标题。钉 engine-pdf（开 `pdfium`，构建和打包跟着改），换 design §4.3 表里的调用；`sha256_hex` 留在 Pomelo | 对照全过（补过连字的页按预期不同）；Pomelo 里除 `print.rs` 的 WebKit 排版外不再直接调 PDFKit |
| 2 扫描件进知识库 | 入库时 PDF 的文字由引擎取（`read(Ocr::auto(), render: None)`：读取、扫描件识别、补连字）；后台队列一次一份、一页一页，来源那一行显示「识别中 第 12/300 页」、能停、重开 App 接着做；升级后已有的扫描件排进队列；第一次加载识别模型显示「准备识别」；识别的段落标「本机识别」。分段和存库照 Pomelo 现有的做，动到数据结构先写进计划 | 扫描 PDF 能搜到、引用带页码；断网能建；文字 PDF 建索引的速度不变 |
| 3 检索带页图 | 命中 PDF 段落时现画那一页（1568px JPEG）随段落给能看图的云端模型，一次最多 6 段（约多 9 千 tokens）；不给图的三种情况照上面。看图上限这些规则都在接线层管 | 测试：三种情况都不发图；发图时页码对 |
| 4 柚子的 PDF 工具 | 用工具包注册上面的 `pdf_*`；`Files::read` 只放行这次提问带的文件和知识库里的文件；密码、Mathpix 密钥经 `Keys`。`pomelo_file` 去掉 PDF（`outline`、`read`、`find`、`images`、`look` 遇到 PDF 都不处理），说明里写清两套各管哪些格式、「PDF 用 `pdf_*`」。`cite.rs` 加一种 PDF 位置：物理页码，另附页标签和框；回答按页引用，点回原文按物理页码跳。长材料预选（提问前先附最相关几段）可以改用引擎的 find、read 取片段，挑哪几段由 Pomelo 定；跨文件、跨知识库的检索仍归 Pomelo | 模型不会把 PDF 交给 `pomelo_file`；引用点得回原页；看图规则、权限边界和以前一样 |
| 5 Pub2MD | 原页图改 `read_each` 逐页画、逐页存、能取消；Mathpix 换成 `submit`（`Submitted` 存进任务文件）、`wait`、`fetch`、`delete`，Word 走 `submit_file`，转 Word、LaTeX 走 `mathpix::convert`，报价和确认照引擎的规矩；模拟模式换 `FakeTransport::echo()`；删掉 `pub2md/mathpix.rs`；旧任务文件升级后照样续跑 | 模拟服务跑完照片、PDF、Word 三种；中途退出再继续不重复上传；旧版留下的半截任务能续跑 |
| 6 收尾 | 钉 `v0.8.0`；下面的验收；升级测试后装正式版；两边的文档和 HANDOFF；真跑 Mathpix（含一次转换）在每版 $1 内 | 验收都过；打 tag `v0.8.0` |

**引擎这边要补的**（engine-pdf v0.8.0）：Mathpix 花钱的规矩和所有 App 共用的账本（`mathpix::spend`，`decisions/0023`，Pomelo Phase 4 时做完）；`mathpix::convert`（`fake` 里也能模拟）；从 Pomelo 旧任务接着跑的 `Submitted`（旧任务文件存的是自己的 `pdf_id`、上传的是整份）。Pomelo 先钉 `v0.7.0`，收尾改钉 `v0.8.0`。

**验收**（Pomelo 没有评测，用真实提问各过几遍）：带 PDF 附件提问，回答引用的页码对；查知识库里的扫描件，能找到、能引用；中文、繁简、跨行的句子能找到；云端模型能看页图、本地模型不给图；Mathpix 先报价、确认了才上传；见字如面导出的 PDF 链接、目录、标题都在。

**过渡期**：每接一个引擎，就从 `pomelo_file` 里拿掉那一种格式，直到它只剩 Pomelo 独有的东西或整个删掉；每拿掉一种都要确认引用、权限、看图规则跟着搬过去了。以后接 Word 补「段落和格子」的引用位置，Excel 补「单元格」。

## v0.9.0 接 Pith（Pith 1.2.0，完成）

全文在 Pith 的 `docs/decisions/0042`（站主看那一份就够，总仓库 `decisions/0009`）；在 Pith 仓库照 Pith 的 `CLAUDE.md` 做，Pith 的会话直接改本引擎、照本仓库的规矩提交和打 tag。

站主定的（2026-11-29 提问）：

- **标注留在 Pith 的库里**（Zotero 的格式），要时「导出带标注的 PDF」由 `edit::apply` 另存一份；PDF 原文件不动。
- **阅读器**：看、查找（走 `pdf_find`）、目录、缩略图、引用跳页亮段，加全套标注、整理页面、表单、签名、密码；改出来的存成 Pith 的新附件。不做可搜索副本。
- 开 `pdfium`（Pith 定），克隆照 Pomelo 的 `scripts/pdfium.sh`。

| Pith 的期 | 用到引擎的哪里 | 引擎要补的 |
| --- | --- | --- |
| 1 换底层 | `research/content.rs` 的取字、`concept/mathpix.rs` 换成 `read(Ocr::auto())`、`mathpix::quote` + `run`（共用账本，App 名「Pith」）；删 `pdf-extract` | — |
| 2 PDF 的字能搜 | 后台取字队列（`read`，逐页、能取消）；给模型 `pdf_info`、`pdf_read`、`pdf_render`、`pdf_find`、`pdf_outline`、`pdf_annotations`、`pdf_mathpix_quote`、`pdf_mathpix` | — |
| 3 PDF 进知识库 | 段落块记物理页码和页标签；引用点开时 `pdf_find` 取框 | — |
| 4 阅读器 | `web/` 套件的 `EditorViewer`、`EditorTools`、查找 | 「标注交给 App 存」：App 交已有标注画出来、能选中改，工具画完交回加改删事件（带选中的字），不进 `Plan`、不写文件；「跳页亮框」：跳到物理页、亮几个框，和查找高亮分开；目录、缩略图只看的用法 |
| 5 整理、表单、签名、密码 ✓ | `organizer`、`outline`、`forms`、签名、保存选项的密码 | 没有要补的；收尾打了 tag `v0.9.0` |
| 7 验收 | Pith 改钉 `v0.10.0`（站主先推引擎） | 站主定（2026-11-29 提问）HANDOFF 留下的标注问题这一期做：选中后拉大小（`onResize`）、选字跨页（`acrossPages`、`continues`）、文本框在页上写字（`editText`、`onText`）；`goToPoint` 回到页里读到的地方。都是加的，默认行为和 v0.9.0 一样；发 `v0.10.0` |

- 改名、删掉、改已有行为的接口先问站主（Pomelo 钉着 `v0.8.0`）；加的、修 Bug 直接做。
- 页码照旧：引擎的 `index` = PDF.js 的 `pageIndex + 1`，Pith 存 `index`、显示 `label`。

## 之后的版本

v1.0.0 跟着 Peck 1.4.0 做完（见上），三个 App 都钉了。之后不排新版本，只在三个 App 使用中维护：修 Bug 升补丁号，App 要新东西时照 `CLAUDE.md`「三」，改名、删掉、改已有行为的先问站主。

## 已知局限

设计如此或系统的限制，不当问题修：

- **第一次本机识别慢**：进程里第一次用识别模型要等 16–33 秒（系统 Vision 的，引擎管不了）；查找的缓存只在进程里。
- **少数页涂黑不交文件**：保存前核对没过就报 `RedactionFailed`、宁可不交（`decisions/0018`）；真实论文 47 份里有 1 份（知网论文第 2 页）。App 照错误提示让用户换个范围或整页处理。
- **转格式只重试「转不出来」**：`mathpix::convert` 只在 Mathpix 报某种格式转不出来时隔一会儿再要一次；网络、服务出错不重试，直接交回错误（转格式不扣费，App 让用户再点一次就行）。
- **不自动花钱**：本机识别读不出或读不准时，引擎不会自己转 Mathpix；要不要用 Mathpix 由 App 或模型照花钱的规矩决定（`decisions/0023`）。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [x] v0.4.0（Peck 1.4.0，2026-11-30 Claude 接管电脑代验，正式版 1.4.0 钉 `v1.0.0`）：① DeepSeek 读 `mixed` 和一篇知网论文，回答按物理页引用、附了页图；② 扫描页本机识别出字、空白页标空白（断网那半站主定不测）；③ 110 页全选识别弹卡片「$0.550」「一次超过 $0.5」，点 DENY 后没有上传、账本没有新内容；只选第 8 页（$0.005）直接识别、结果标第 8 页、账本记成 Peck；④ 坏文件、加密文件各一句看得懂的提示，读 PDF 时 Peck 没起 `osascript`。
- [x] v0.5.0 标注（2026-11-26 Claude 代验，见 HANDOFF；修了便签弹窗）。在试用页打开一份真实论文（含一份知网论文），添加高亮、下划线、删除线、便签、文本框（写中文）、绘图、形状、签名、图片和链接。删掉一个已有标注，保存后用「预览」核对位置和外观。
- [x] v0.5.0 页面和目录（2026-11-26 Claude 代验；修了试用页新目录项指向页底）。在试用页删一页、转一页、把另一份 PDF 插到中间，添加一项目录。用「预览」核对页序、旋转、目录及内部链接。
- [x] v0.5.0 表单和密码（2026-11-26：Claude 验填值、「预览」要密码、去密码和烧平；站主在 Chrome 输密码后四个值都对。Edge 新版阅读器不显示加密表单的控件，是 Edge 的限制，站主定不处理）。
- [x] v0.6.0（2026-11-27 Claude 代验）：试用页里拖动、删除、涂黑一篇真实论文，把中文扫描件转成可搜索副本；「预览」里搜得到扫描页的字、高亮落在原字上；全选复制涂黑副本，剪贴板里没有框里的字。
- [x] v0.7.0（2026-11-30 Claude 代验，命令行 v1.0.0）：`tools` 列出 17 个工具；读 `text_zh` 第 1 页字对；繁体「東岸的薄霧漸漸散去」找到简体原文第 1 页、高亮整句；扫描页「quiet valley」本机识别找到第 2 页（新进程第一次加载识别模型约 30 秒）；Mathpix 第 8 页报价 $0.005、不用问；110 页不加 `--yes` 只交回报价和原因（「这一次预计 $0.550，超过 $0.5」），退出码 3，什么都没上传。
- [x] v0.8.0（Pomelo 1.2.0；2026-11-30 Claude 接管电脑在 Pomelo 1.2.1 正式版代验，钉 `v1.0.0`，五条都过；① 验出点引用只给字、不画那一页，Pomelo 1.2.1 修了重验）：Pomelo 正式版里 ① 扫描 PDF 进知识库后能搜到、引用带页码，点回原文落在那一页 ② 柚子引用 PDF 段落时云端模型能说出那一页图表的内容，本地模型不给图 ③ 带 PDF 附件提问，柚子用 `pdf_*` 工具、引用的页码对 ④ Pub2MD 原页图和以前看起来一样（知网文件边缘少一截除外）⑤ 见字如面导出的 PDF 链接、目录、标题都在。
- [x] v0.9.0（2026-11-30 Claude 接管电脑在 Pith 1.2.1 正式版代验，钉 `v1.0.0`：15 页扫描论文的引用标「第 12 页」，点「在阅读器里打开」落在 12 / 15，引的两句都在这一页）：Pith 里一条来自扫描论文的引用，点回去落在阅读器的同一页。
