# CHANGELOG

记录各版本的公共接口变化和 App 升级事项。

## v1.0.3（2026-12-01）

- 改钉 engine-core `v0.5.1`（统一钉最新版本，总仓库 `decisions/0017`）：`pdf_find` 的查询开头、结尾是紧挨字母的横线时（「-MM」「self-」）也找得到，范围连横线交回（engine-word v0.4.0 收尾时发现，站主定当轮修、全部改钉）。别的接口和行为不变。
- **App 升级要改的**：改钉 `v1.0.3`，什么都不用改。

## v1.0.2

- **碎行的文字层**（Pith 1.3.0 验收发现，design §2.4）：Notion、Chrome 打印成的 PDF（Type3 字体）在 PDFKit 里被切成一两个字一行（「t / he Trump administrat / ion」），以前照 `Text` 交回，App 切块、查找、引用都坏。判断（`read::fragmented`，只看文字）：有字的行至少 20 行，一两个字母或汉字的碎片行占 30% 以上，且平均每行不到 10 个字。真实论文、杂志 38 份 903 页一页都不报，两份 Notion 导出的新闻 7 页全报。
  - **开了 `pdfium`**：换成 PDFium 同一页的字（整行、不用识别），照旧是 `Text`；`find` 按 PDFium 的字和字形框找，来源 `text`。PDFium 也碎、或字数差得多（不到 90%）时照下一条。
  - **没开 `pdfium` 或换不了**：当扫描页那样处理：`ocr = Off` 交 `NoText { reason: Fragmented, partial }`（`partial` 是原样的碎行），开了识别交 `Ocr`（`why = OcrReason::Fragmented`）；`find` 开着 `ocr` 就识别整页，来源 `ocr`；`searchable` 给这页加识别层。`pdf_read` 提示用 `pdf_ocr`（data 标 `note: "fragmented"`）。
- **Rust 新加**：`engine_pdf::fragmented(text)`（App 认出以前存下的碎文字用，Pith 1.3.1 拿它挑旧版读碎的 PDF 重读）；`NoTextReason::Fragmented`、`OcrReason::Fragmented`（两个枚举都没标 `non_exhaustive`，穷举匹配的要补一支；三家 App 都没有）；`samples::fragmented()`、`samples::FRAGMENTED_TEXT`（`samples` feature：一页 PDFKit 会切碎、PDFium 读得整的样本，App 测自己的接法用）。
- 工具：`pdf_read` 的 `note` 多了 `fragmented`，`ocr` 参数的说明加上「切碎」。别的接口和默认行为不变；不碎的页逐字和 v1.0.1 一样。
- **App 升级要改的**：改钉 `v1.0.2`。按「`NoText` 就识别」接的（Pith 的后台取字、导入）不用改；把有 `partial` 的 `NoText` 当插图页跳过的（Pomelo 的扫描件队列，`mostly_text` 时）让 `Fragmented` 也去识别。

## v1.0.1

- **工具结果提示换用 `pdf_ocr` / `pdf_mathpix`**（站主 2026-11-30 定门槛，design §2.4）：只在结果里加一句、data 里标一下，不改分类、不自动识别、不自动花钱。
  - 文字层少于 500 字、页图上文字层框外像字的小块占整页 2.5% 以上（盖了声明的扫描页）：`pdf_read` 那一页后面提示，data 标 `note: "hidden_text"`；`pdf_find` 末尾列出这些页（只在文字层里找了），data 附 `notes.hidden_text`。
  - 本机识别最低一档置信度（0.3）的行占识别出的字 15% 以上：`pdf_read`（开了 `ocr`）、`pdf_ocr` 那一页后面提示，data 标 `note: "uncertain_ocr"`；`pdf_find` 附 `notes.uncertain_ocr`。
- **Rust 新加**：`OcrText::uncertain()`；`find::find_noted` 交回 `(Found<Location>, find::Notes)`（`find::find` 不变、不多花时间）。
- 工具说明没改；三个工具的 `result` 和 `result_schema` 多了上面的字段。别的接口和默认行为不变。
- **内部清理**（行为不变）：页码越界检查、页码列表、矩形检查、CoreGraphics 框的换算各只留一份；转格式重试的等待用 Mathpix 轮询的同一个；Web 套件的坐标换算、盖在页上的层合成一份（`web/src/geometry.ts`，不对外导出）；`make_scan` 例子不再截断带点的文件名。
- **App 升级要改的**：没有。按工具名覆盖了说明的照旧；直接把 `data` 交给模型或界面的，多出的 `note`、`notes` 可以不管。

## v1.0.0（完全体，跟着 Peck 1.4.0）

- **完全体**：Peck 1.4.0、Pith 1.2.0、Pomelo 1.2.0 都照工具包接上，各自删掉了自己的 PDF 实现。开发状态到此结束，之后在三个 App 使用中维护；不冻结接口，改名、删掉、改已有行为的照旧先问站主（总仓库 `decisions/0015`、`0009`）。
- **转格式重试一次**：`mathpix::convert` 里 Mathpix 报某种格式转不出来（`MathpixErrorKind::Processing`）时，隔 `Options::convert_retry_after`（新字段，默认 15 秒；`Duration::ZERO` 不重试）只把那几种再交一次；第二次还不行、或交不上去，交回第一次的结果；等的时候按停马上停（`Error::Cancelled`）。转格式不扣费（站主 2026-11-30 看过 Mathpix 后台，`decisions/0024`），重试不多花钱。
- 改钉 engine-core `v0.5.0`（只多了段落的稳定编号 `stable_id`，本引擎用到的接口不变）。
- 别的接口和默认行为不变。
- **App 升级要改的**：用字面量建 `mathpix::Options` 又没写 `..Default::default()` 的，补 `convert_retry_after`（三家都用 `..Default::default()`，不用改）；自己在 App 里重试转格式的（Pomelo 隔 15 秒再要）删掉那段，不然一种格式会重试两次。Peck 1.4.0 是第一次接（工具包的 8 个只读工具 + Mathpix，不开 `pdfium`），不用迁移。

## v0.10.0（跟着 Pith 1.2.0 第 7 期）

- **Web：标注拉大小**（`AppMarks` 的 `onResize`）：给了 `onResize`，选中的文本框、矩形、椭圆、手绘在四个角出手柄（`.engine-pdf-mark-handle`，`data-handle` 是屏幕上的 `nw` / `ne` / `sw` / `se`），直线、箭头在两头（`start` / `end`）；拖手柄对角不动（不翻过去，最小 4 pt），手绘照比例缩放；放手调 `onResize(id, { rects, points })`。鼠标停在手柄上时容器上标 `data-engine-mark-handle`（`nwse`、`nesw`、`point`），App 换光标。纯函数 `resize(mark, grip, to)` 导出（grip 是拖着的角的 PDF 坐标，或 `"start"` / `"end"`）。
- **Web：文字标注跨页**（`acrossPages: true`）：开了以后 `selectionBox()` 也认跨页的选区（多交回 `last`：最后一页），`fromSelection(kind)` 的草稿把后面几页的框放在 `continues`（`AppMarkPart`：页、框、这一页的字），`selected` 是整段。`AppMark.continues` 让一个标注画在几页上、哪一页点都选中同一个 id。`pagesOf`、`rectsOn` 是纯函数。不开时和 v0.9.0 一样（跨页 null）。
- **Web：文本框在页上写字**（`onText`、`editText(id)`、`editing`）：给了 `onText`，`editText(id)` 在页上那个框的位置出一个 `textarea.engine-pdf-mark-editor`（字号、行距、内边距和画出来的一样，`--engine-pdf-mark-color` 是标注的颜色，样式交给 App），双击文本框也会；失焦、Esc、⌘↩ 算写完，字改了调 `onText(id, text)`。打字时的 Delete、方向键不往外传。缩放、换成别的画图工具时先写完；换回「选择」不收起（App 建好文本框就换回选择）。
- **Web：回到页里读到的地方**：`EditorViewer.goToPoint(page, { x, y })` 把那一页上的一点（PDF 坐标）放到左上角；PDF.js 的 `updateviewarea` 交的 `location.top`、`left` 就是这一点（Zotero 存阅读位置的样子）。
- Rust 没改。原有接口和默认行为不变。**App 升级要改的**：没有；要用就接上面几样（Pith 1.2.0 第 7 期都接了）。

## v0.9.0（跟着 Pith 1.2.0）

- **Web：标注交给 App 存**（`web/src/marks.ts`，Pith 第 4 期）：`AppMarks(viewer, { onCreate, onSelect, onMove })`。App 用 `setMarks` 交已有的标注（`AppMark`：物理页、PDF 坐标的框和线、CSS 颜色、文本框的字），套件画在页上（`.engine-pdf-marks` 的 SVG，样式交给 App）、能点选、能拖着挪（文字标注不挪）；十种工具（高亮、下划线、删除线、便签、文本框、手绘、矩形、椭圆、直线、箭头）画完交回草稿（`AppMarkDraft`，文字标注带选中的字），**不进 `Plan`、不写文件**，App 存好再 `setMarks`。`fromSelection(kind)`、`selectionBox()` 给 App 的浮动工具条用；`mergeLines`、`shift` 是纯函数。
- **Web：跳页亮框**：`EditorViewer.spotlight(page, rects, { scroll, at })` 跳到物理页、亮出几个框（`.engine-pdf-spot`），和查找的高亮分开；`clearSpotlight()`。页面还没画出来时先跳页，画好再滚到框。
- **Web：只看的目录**：`readOutline(pdf)` 把 PDF 自己的目录解析成物理页码（`OutlineEntry`，解析不了是 `null`）；缩略图照旧用 `renderThumbnail`。
- Pith 第 5 期（整理页面、表单、签名、密码）用的是已有的 `PageOrganizer`、`OutlineEditor`、`remapOutline`、`captureFields`、`EditorViewer.insertSignature` / `capture`、`edit::apply` 的 `Save`（`lock`、`remove_password`、`flatten`），没有新接口。接的时候记下的：`Lock` 的打开密码不能和权限密码相同（`InvalidPasswordOptions`），App 要「打开就要密码」时权限密码另给一个；有表单的文件调了页序要 `flatten`；PDF.js 编辑器的小工具条（签名旁边的「删掉」）没接 l10n，按钮提示是英文，样式变量 `--editor-toolbar-*` 由 App 定。
- Rust 没改。原有接口不变。**App 升级要改的**：没有；要用就接上面几样。

## v0.8.0（跟着 Pomelo 1.2.0）

- **Mathpix 花钱的规矩和共用账本**（`decisions/0023`，总仓库 `decisions/0011`）：规矩和账本是 engine-core v0.4.0 的 `spend`，`mathpix::spend` 只再导出（`Ledger`、`Book`、`Entry`、`Why`，`ASK_ABOVE_USD` $0.5、`DAY_LIMIT_USD` $5、`WINDOW` 24 小时）。`mathpix::Options` 多了 `ledger`（默认共用账本）、`app` 和 `book()`（Mathpix 这一份账）；每次真正上传记一行到 `<底>/engine-pdf/mathpix-ledger.jsonl`。工具包照同一份账本定要不要问：`toolkit.call` 要问时经 `Ctx.approve` 问，`prepare` 交回 `needs_confirm()` 和 `why()`，App 问过用户、同意了 `prepared.approve()` 再 `run`（没同意的 `run` 报 `denied`，不上传）；`pdf_mathpix` 的清单确认是 `never`，`pdf_mathpix_quote` 的结果带 `ask`、`why`。命令行 `tools::terminal_toolkit` 和 App 一样照规矩，不用问的直接执行，记账名「命令行」。钉 engine-core `v0.4.1`（git tag）。
- **工具层多导出了**：`tools::Toolkit`、`tools::Prepared`（App 不用再直接依赖 engine-core）、`tools::to_openai`、`tools::to_anthropic`。
- **转格式**（`decisions/0024`）：`mathpix::convert(mmd, formats, keys, opts, cancel)` 把 MMD 交给 `/v3/converter`，等每种格式转好、逐个下载，交回 `Vec<Converted>`（某种没转成的写在它自己的 `result` 里）；格式见 `CONVERT_FORMATS`（docx、pdf、latex.pdf、tex.zip、html.zip、md.zip、pptx），请求体上限 `MAX_CONVERT_BYTES`。Mathpix 价目表没列这一项：不报价、不问、不记账。`FakeTransport::echo` 也模拟它。
- **Word 记账**：`submit_file` 上传时按传入的估计页数记一笔（`estimated`），`wait` 拿到服务报的页数后补记多出来的（只补一次，记在 `Submitted` 里）。
- **接着跑别处上传的**：`Submitted::uploaded(pdf_id, pages, opts)`，用 App 自己存的 `pdf_id`（整份 PDF 的页数，Word 为 `None`）接着 `wait`、`fetch`，不补记账。
- **模拟服务**：`echo` 里没有字、有图的页交回「（模拟识别：第 n 页是图片）」，空白页仍是空的。
- **页图上画框**：`Document::page_box(page)` 交回 CropBox 和旋转，`PageBox::on_image(&rect)` 把查找、OCR 的框（PDF 坐标）换成 `render` 页图上的位置（左上原点、按宽高比例），四种旋转和 CropBox 偏移都对。
- **App 升级要改的**：用字面量建 `mathpix::Options` 的要补 `ledger`、`app`（或 `..Default::default()`）；开发版和测试设 `ledger: Ledger::At(底)` 或 `Ledger::Off`，别写进共用账本——`At` 给的是底目录，账本在它下面的 `engine-pdf/mathpix-ledger.jsonl`；判断要不要问用 `prepare` 交回的 `needs_confirm()` / `why()`（或 `options.book().approval(Some(usd))`），`Ledger` 自己不再有 `approval`、`record`、`entries`，这些在 `Book` 上；`Entry` 的 `pages` 换成 `unit`、`units`，多了 `estimated`；`Approve` 只在规矩要求、且走 `toolkit.call` 时被问；先 `prepare` 再 `run` 的，用户同意后要 `prepared.approve()`。

## v0.7.0

- **工具包**：17 个工具（`tools/*.json`），`tools::manifest`、`tools::call`、`tools::toolkit_with_mathpix`，命令行 `engine-pdf tools / describe / call`。App 按工具名覆盖说明、默认值、上限、确认或关掉；页图和新文件作附件；Mathpix 先报价、每次确认才联网。`pdf_read` 有 `max_images`（App 按模型窗口定一次附几张）。接线见 `docs/toolkit.md`。
- **查找**：`find::find` 和 `pdf_find`。归一化来自 engine-core（简繁、全角半角、连字、断词、软连字符）；没有整句时按同页共现的词找；交回原文、物理页码、页标签、按行的坐标框、来源（原文 / 本机识别）。扫描页复用可搜索层或现做 Vision；按文件内容缓存，同一份文件再查很快。
- **开 `pdfium` 时补连字**：PDFKit 在部分期刊把 fi、fl 连字取成 `f` 或空格，`read`、`Document::text`、`find` 现在按 PDFium 的字补回来（顺序照 PDFKit），并收紧个别中文字体偏高的查找框（`decisions/0022`）。不开 `pdfium` 的结果和以前一样。PDFium 被同进程别的代码先绑定时，引擎当没有 PDFium，不再崩。
- **Web**：`ViewerOptions.search(query, signal)` 接 App 的查找结果；`EditorViewer.find` 改成异步，按框高亮、跳页；`onFind` 多了第三个参数 `{ pending, result }`，前两个不变。不再用 PDF.js 自带的查找。
- **Rust**：钉 engine-core `v0.2.1`。`Cancel` 改由 engine-core 导出，用法不变；工具层类型在 `engine_pdf::tools` 下（`ToolError`、`Quote`、`Usage` 等），`Error`、`mathpix::Failure` 能转成 `ToolError`。原有接口不变。
- **App 升级要改的**：Rust 不用改；用了 Web 套件查找的，传 `search`、`await` 新的 `find`、自己写高亮样式。

## v0.6.0

- **可搜索扫描件**：`searchable(doc, pages, opts, cancel, progress)` 用 Vision 本机识别选中的扫描页，lopdf 写入不可见文字层（字和扫描图上的字对齐）。选页用原始物理页码；已有文字层的页跳过。加密文件先用权限密码打开，经 `edit::apply` 去密码。不需要 `pdfium`。
- **读回 OCR**：`read`、`read_each` 新增 `Content::SearchableText(String)`，按识别时的阅读顺序交回，换页序、合并后照样认得；`Summary::ocr` 计入这些页。穷尽匹配 `Content` 的要补分支。
- **对象编辑和涂黑**（feature `pdfium`，默认关）：`Document::objects(page)` 列出页面对象；`Plan.objects` 移动、删除可见的文字和图片，`Plan.redact` 在普通编辑之后涂黑。对象编号只由文件内容决定，同一份文件每次列出都一样。改动只写在那几条指令上，别处原样保留（`decisions/0019`）。Rust 直接初始化完整 `Plan` 的要补这两个字段，原来的 Plan JSON 照用。关掉 `pdfium` 时返回 `Error::PdfiumUnavailable`。
- **新错误**：`PdfiumUnavailable`、`ObjectNotFound`、`ObjectNotEditable`（字宽拿不准、删掉后会挪动同一行后面的字等）、`ObjectEditFailed`（对不上对象清单，或改完页面别处会变）、`RedactionFailed`、`RedactionSharedImage`。穷尽匹配 `Error` 的要补分支。
- **Web 套件和试用页**：`EditorTools` 支持对象点选、框选、拖动、删除，涂黑先画草稿、经 `confirmRedactions` 确认。App 用 `setPageObjects` 交对象清单。试用页加「生成可搜索副本」，开 `pdfium` 后加「选对象」「涂黑」。
- **分发**：开 `pdfium` 时静态链接预编译 PDFium（macOS arm64，二进制约 +7.3 MiB），随 App 附上 `THIRD_PARTY.md` 所列通知。

## v0.5.2

- 设密码的输出改由 lopdf 加密（同样是 128 位 RC4），PDFKit 只核对。以前用 PDFKit 加密，带表单的文件即使没有打开密码，在 Edge 里控件也全不显示。接口不变。
- 已知、不处理（站主定）：设了打开密码的表单，Edge 新版阅读器（Adobe 引擎）不显示控件；Chrome、「预览」、PDF.js、PDFium 都正常，网上有 Acrobat 自己生成的文件同样的报告。

## v0.5.1

v0.5.0 没单独打 tag，内容都在本版（下面 v0.5.0 一节照样适用）。本版是在「预览」里验收后的修正：

- 新加的便签带一个收起的弹窗（`/Popup`），「预览」里点便签图标才会展开批注文字。接口不变。
- 试用页新增目录项指向所选页的顶端（以前是页底）。App 自己做目录编辑时，`Target::Page.y` 也请用页顶（裁切框上沿），不要给 0。

## v0.5.0

页面与结构、预览级编辑（`ROADMAP.md` v0.5.0）。

- **页标签行为变了**：源文件没有 `/PageLabels` 时，`Document::label` 和逐页读取的 `label` 返回 `None`（以前给物理页码的数字，和 PDF.js 不一致）。App 显示时回退到物理页码。
- **读**：`Document::info`、`outline`、`annotations(page)`、`fields(&Cancel)`；`open_with_password` / `from_bytes_with_password` 收 `Zeroizing<String>`。
- **改**：`edit::apply(doc, others, &Plan, &Save, &Cancel)` 交回新字节，原文件不动。`Plan` 管页序（合并、插入、删除、旋转、重排、抽页）、加删标注（10 种）、填表、目录、文件信息；`Save` 管烧平、设密码、去密码。`Plan` 的 JSON 是 camelCase、`kind` 标签，和 `web/src/plan.ts` 一一对应。
- **写法**：lopdf 在原文件的对象上写（`decisions/0017`）。页序不变时其余内容原样保留；调页序时页标签、链接、目录、结构树跟着页走。
- **新建**：`compose::images` 照片打包，`compose::assemble` 拼 PDF（带链接、目录、信息）。
- **Web 套件**：`web/`（`@elenskye/engine-pdf-web`），PDF.js 6.5 上的无样式编辑逻辑，App 从同一 tag 构建离线包（`decisions/0016`）。试用页 `examples/studio`。
- **`Error` 新增种类**：密码（`WrongPassword` 等 4 种）、改动单（`InvalidSource`、`InvalidRotation`、`InvalidTarget`、`InvalidGeometry` 等）、表单（`FieldNotFound` 等）、新建（`EmptyImages`、`ImageInput`、`EmptyAssembly`）。`Error` 没标 `non_exhaustive`，App 里穷尽的 `match` 要补分支。
- 新依赖 `lopdf`（MIT，仅 macOS）。

## v0.4.0

先单独发版（2026-11-25 站主定），让 v0.5.0 开工；Peck 接入时再发现的引擎问题走之后的版本。

- **默认每页都附页图**：`ReadOptions::default()` 的 `render` 从 `None` 改成 `Some(Render::jpeg(1568))`，空白页、读失败的页除外（`decisions/0007`）。只要文字、不给模型看的场景（建索引、存库）请显式写 `render: None`。
- 去掉 `Render::only_no_text()`（只给没取到字的页出图）。

## v0.3.0

本机 OCR 和 Mathpix。

- **本机 OCR**：`Document::ocr`、`ocr::warm_up`、`OcrOptions`（默认简体、繁体、英文）。结果有按阅读顺序拼好的文字（两栏、多栏、通栏标题都排对）、逐行置信度和框（原 PDF 坐标）。
- **逐页读取**：`ReadOptions { ocr: Ocr::auto(), .. }` 让文字层不够或乱码的页走 OCR。新增 `Content::Ocr`、`NoTextReason::NothingRecognized`、`Error::Ocr`、`Summary::ocr`。`Ocr`、`ReadOptions` 不再是 `Copy`，要复制时 `clone()`。
- **Mathpix**：`quote` / `quote_with_options` 本地报价（不联网），确认后 `run`；或分步 `submit`（`Submitted` 可序列化）/ `wait` / `fetch` / `delete`；Word 用 `submit_file`。成功、失败都带 `Usage`，结果映射回原页码（`Mapping::Exact` / `Approximate`）。错误是 `Error::Mathpix(MathpixError)`。
- **日志**：引擎在编译期关掉 `log` 的 TRACE（`ureq` 会在 TRACE 里记下密钥），用同一个 `log` 的 App 也跟着没有 TRACE，DEBUG 及以上照常（`decisions/0006`）。
- **测试工具**：feature `fake`（`FakeTransport::scripted` / `echo`，给 App 的模拟模式）；`samples::scan` 把任意一页做成仿扫描件；`probe` 加 `--ocr`、`--mathpix <页码>`；`examples/make_scan`。

## v0.2.0

首个可用版本：本机读取。

- `Document`：从路径或字节打开（`NotPdf`、`Damaged`、`Locked` 分开报；文件头前的杂字节容忍到 1024 字节），`page_count`、`label`、`text`、`render`（JPEG / PNG / 灰度，画 CropBox，带旋转）、`image_counts`、`split`。`Document` 不跨线程。
- `read` / `read_each`：逐页分类为 `Text`、`Blank`、`NoText { reason, partial }`、`Failed`；按传入顺序、允许重复，越界页交 `Failed` 后接着读；`Flow::Stop` 提前结束，交回 `Summary`。`ReadOptions` 可调三个阈值、要不要附图。
- `Cancel`（跨线程取消，每页检查）、`Error`（中文 `Display`）、`pages::parse`（Peck 的页码语法）。
- feature `samples`：生成测试 PDF（`Sample`）和手写边界页（`raw_pdf`）。`examples/probe` 人工验收用。
- 还没有 OCR 和 Mathpix（`Ocr` 只有 `Off`）。

## v0.1.0（未打 tag）

- 初始化仓库，包含设计稿 `docs/design.md`、选型 `docs/decisions/0001–0004` 和 Phase 计划 `ROADMAP.md`。
- 还没有可用的接口（只有 `VERSION`），App 不要引用这一版。
