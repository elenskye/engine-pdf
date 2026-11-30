use crate::{Cancel, Document, Error, Image, ImageFormat, OcrOptions, OcrReason, OcrText};

/// 没有可用文字层的页要不要在本机识别。
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Ocr {
    #[default]
    Off,
    Auto(OcrOptions),
}

impl Ocr {
    /// 使用默认语言自动识别。
    pub fn auto() -> Self {
        Self::Auto(OcrOptions::default())
    }
}

/// `read` / `read_each` 的选项。默认：不开 OCR；**每页都附 1568px 的 JPEG 页图**（空白页、读失败的页除外），
/// 看不看图由模型决定（`decisions/0007`）；阈值见各字段。
#[derive(Clone, Debug)]
pub struct ReadOptions {
    pub ocr: Ocr,
    /// 附什么样的页图，见 [`Render`]。默认 `Render::jpeg(1568)`：给模型看的场景照默认就行；
    /// 做索引、存库这类不给模型看的场景设成 `None`，省下画图的时间。
    pub render: Option<Render>,
    /// 文字层至少要有这么多个非空白字符才算能代表整页（默认 20，沿用 Peck、Pith）。
    pub text_min_chars: usize,
    /// 深色像素占比严格低于该比例时判为空白，取值 0–1。
    pub blank_max_dark_fraction: f64,
    /// 可疑字符占比严格高于该比例时判为乱码，取值 0–1。
    pub garbled_min_fraction: f64,
}

impl Default for ReadOptions {
    fn default() -> Self {
        Self {
            ocr: Ocr::Off,
            render: Some(Render::jpeg(1568)),
            text_min_chars: 20,
            blank_max_dark_fraction: 0.002,
            garbled_min_fraction: 0.20,
        }
    }
}

/// 附页图的设置：格式、最长边、最多几张。空白页和读失败的页不附图，其余每页都附。
#[derive(Clone, Copy, Debug)]
pub struct Render {
    format: ImageFormat,
    max_side: u32,
    limit: usize,
}

impl Render {
    pub fn jpeg(max_side: u32) -> Self {
        Self::new(ImageFormat::Jpeg, max_side)
    }

    pub fn png(max_side: u32) -> Self {
        Self::new(ImageFormat::Png, max_side)
    }

    pub fn gray(max_side: u32) -> Self {
        Self::new(ImageFormat::Gray, max_side)
    }

    fn new(format: ImageFormat, max_side: u32) -> Self {
        Self {
            format,
            max_side,
            limit: usize::MAX,
        }
    }

    /// 本次读取最多附上 `limit` 张图（默认不限）。
    pub fn at_most(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }
}

/// 读出来的一页。
#[derive(Debug)]
pub struct Page {
    /// 原文件的物理页码，从 1 起。引用、存库一律用它。
    pub index: u32,
    /// 页标签，显示用。见 [`Document::label`]。
    pub label: Option<String>,
    pub content: Content,
    /// 页图。按 [`ReadOptions::render`] 默认每页都有，空白页、读失败的页没有。
    pub image: Option<Image>,
}

/// 一页读出来是什么。
#[derive(Debug)]
pub enum Content {
    /// 文字层就能代表这一页：字数够、不是乱码；或者页面上除了这几个字别无他物（只有页码、一句标题的页）。
    Text(String),
    /// 引擎先前在本机识别并写入 PDF 的文字，保留识别时的阅读顺序。
    SearchableText(String),
    /// 文字层不足或乱码，用 Vision 识别出了文字。
    Ocr(OcrText),
    /// 空白页：没有文字层，页面几乎全白。
    Blank,
    /// 页面上有画面，但没取到能代表它的字（扫描页、图、只有几个字的图文页）。
    /// `partial` 是文字层里那几个字（可能为空；乱码时为空），App 可以和页图一起用。
    NoText {
        reason: NoTextReason,
        partial: String,
    },
    /// 这一页读失败，其他页照常。
    Failed(Error),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoTextReason {
    /// 文字层太少或没有，且没开 OCR。
    OcrOff,
    /// 文字层是乱码（字体没带文字对照表），且没开 OCR。
    Garbled,
    /// 页面有内容，但 OCR 未识别出文字。
    NothingRecognized,
}

/// `read_each` 回调的返回值：接着读，或到此为止。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Flow {
    Continue,
    Stop,
}

/// `read_each` 读完（或停下）时的计数。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Summary {
    pub processed: usize,
    pub text: usize,
    /// 本次识别或从 PDF 中读回先前识别结果的页数。
    pub ocr: usize,
    pub blank: usize,
    pub no_text: usize,
    pub failed: usize,
    pub images: usize,
}

/// 按传入顺序收集结果，允许重复页码。页数多时用 [`read_each`]。
pub fn read(
    doc: &Document,
    pages: &[u32],
    opts: &ReadOptions,
    cancel: &Cancel,
) -> Result<Vec<Page>, Error> {
    let mut results = Vec::new();
    read_each(doc, pages, opts, cancel, |page| {
        results.push(page);
        Flow::Continue
    })?;
    Ok(results)
}

/// 按传入顺序逐页调用回调，允许重复页码。越界和其他单页错误以 `Content::Failed` 交付。
/// 回调可返回 [`Flow::Stop`] 提前结束并取回摘要。
pub fn read_each(
    doc: &Document,
    pages: &[u32],
    opts: &ReadOptions,
    cancel: &Cancel,
    mut on_page: impl FnMut(Page) -> Flow,
) -> Result<Summary, Error> {
    cancel.check()?;
    let mut summary = Summary::default();
    for &index in pages {
        cancel.check()?;
        let (label, mut content) = match doc.page(index) {
            Ok((label, text, true)) => (label, Content::SearchableText(text)),
            Ok((label, text, false)) => {
                let content = match classify(doc, index, text, opts, cancel) {
                    Ok(content) => content,
                    Err(Error::Cancelled) => return Err(Error::Cancelled),
                    Err(error) => Content::Failed(error),
                };
                (label, content)
            }
            Err(error) => (None, Content::Failed(error)),
        };

        let mut image = None;
        if let Some(render) = opts.render {
            if summary.images < render.limit
                && !matches!(content, Content::Failed(_) | Content::Blank)
            {
                match doc.render(index, render.format, render.max_side) {
                    Ok(rendered) => {
                        image = Some(rendered);
                        summary.images += 1;
                    }
                    Err(error) => content = Content::Failed(error),
                }
            }
        }

        summary.processed += 1;
        match &content {
            Content::Text(_) => summary.text += 1,
            Content::Ocr(_) | Content::SearchableText(_) => summary.ocr += 1,
            Content::Blank => summary.blank += 1,
            Content::NoText { .. } => summary.no_text += 1,
            Content::Failed(_) => summary.failed += 1,
        }
        if on_page(Page {
            index,
            label,
            content,
            image,
        }) == Flow::Stop
        {
            break;
        }
    }
    Ok(summary)
}

pub(crate) fn classify(
    doc: &Document,
    index: u32,
    text: String,
    opts: &ReadOptions,
    cancel: &Cancel,
) -> Result<Content, Error> {
    let (total, garbled) = text_quality(&text, opts.garbled_min_fraction);
    if total >= opts.text_min_chars.max(1) && !garbled {
        return Ok(Content::Text(text));
    }

    let gray = doc.render(index, ImageFormat::Gray, 64)?;
    let dark = gray.bytes.iter().filter(|&&value| value < 240).count();
    if (dark as f64 / gray.bytes.len() as f64) < opts.blank_max_dark_fraction {
        // 页面几乎全白：有正常的字就是一张只有这几个字的页，没有就是空白页。
        return Ok(if total > 0 && !garbled {
            Content::Text(text)
        } else {
            Content::Blank
        });
    }

    let reason = match &opts.ocr {
        Ocr::Off if garbled => NoTextReason::Garbled,
        Ocr::Off => NoTextReason::OcrOff,
        Ocr::Auto(options) => {
            cancel.check()?;
            let result = doc.ocr(index, options);
            cancel.check()?;
            let mut result = result?;
            if !result.lines.is_empty() {
                result.why = if garbled {
                    OcrReason::Garbled
                } else {
                    OcrReason::NoTextLayer
                };
                return Ok(Content::Ocr(result));
            }
            NoTextReason::NothingRecognized
        }
    };
    let partial = if garbled { String::new() } else { text };
    Ok(Content::NoText { reason, partial })
}

/// 文字层少于这么多个非空白字的页，才去看页图上有没有文字层外的大段字。
const HIDDEN_MAX_CHARS: usize = 500;
/// 看的灰度页图最长边：正文的字在这个大小下多半是分开的小块。
const HIDDEN_SIDE: u32 = 1024;
/// 灰度低于它算深色，扫描件发灰的底色不算。
const HIDDEN_INK: u8 = 128;
/// 文字层框外、像字的深色小块占整页的比例达到它，就说页图上还有大段字（站主 2026-11-30 定）。
/// 真实论文里文字层少于 500 字的页最高 3.25%（一张满是字的清单图），盖了声明的扫描页 5%–11%。
const HIDDEN_MIN_GLYPH_INK: f64 = 0.025;

/// 文字层只有几行、页图上却还有大段字不在文字层里：像 JSTOR 那种扫描页上盖了一两行声明，
/// 正文其实在图里。不改这一页怎么读，只给交给模型的结果加一句提示。
pub(crate) fn hidden_text(doc: &Document, index: u32, text: &str) -> Result<bool, Error> {
    if text_quality(text, 1.0).0 >= HIDDEN_MAX_CHARS {
        return Ok(false);
    }
    let page_box = doc.page_box(index)?;
    let gray = doc.render(index, ImageFormat::Gray, HIDDEN_SIDE)?;
    let (width, height) = (gray.width as usize, gray.height as usize);
    // 文字层每一行的框，四边各放宽 1 像素。
    let mut covered = vec![false; width * height];
    let span = |start: f64, size: f64, total: usize| {
        let low = ((start * total as f64).floor() as usize).saturating_sub(1);
        let high = (((start + size) * total as f64).ceil() as usize + 1).min(total);
        low..high.max(low)
    };
    for rect in doc.line_rects(index)? {
        let rect = page_box.on_image(&rect);
        let columns = span(rect.x, rect.width, width);
        for row in span(rect.y, rect.height, height) {
            covered[row * width + columns.start..row * width + columns.end].fill(true);
        }
    }
    let ink = glyph_ink(&gray.bytes, width, &covered);
    Ok(ink as f64 >= HIDDEN_MIN_GLYPH_INK * gray.bytes.len() as f64)
}

/// 没被罩住的深色像素里，落在像字的小连通块（四邻接）里的个数。像字：外框高不到 24、宽不到 160 像素
/// （按 1024 的页图），至少 3 个像素；照片、图表的大块和零星的噪点都不算。
fn glyph_ink(gray: &[u8], width: usize, covered: &[bool]) -> usize {
    let dark = |at: usize| !covered[at] && gray[at] < HIDDEN_INK;
    let mut seen = vec![false; gray.len()];
    let mut stack = Vec::new();
    let mut ink = 0;
    for start in 0..gray.len() {
        if seen[start] || !dark(start) {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let (mut area, mut left, mut right, mut top, mut bottom) =
            (0, usize::MAX, 0, usize::MAX, 0);
        while let Some(at) = stack.pop() {
            area += 1;
            let (x, y) = (at % width, at / width);
            (left, right, top, bottom) = (left.min(x), right.max(x), top.min(y), bottom.max(y));
            let neighbours = [
                (x > 0).then(|| at - 1),
                (x + 1 < width).then(|| at + 1),
                (y > 0).then(|| at - width),
                (at + width < gray.len()).then(|| at + width),
            ];
            for next in neighbours.into_iter().flatten() {
                if !seen[next] && dark(next) {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        if bottom - top < 24 && right - left < 160 && area >= 3 {
            ink += area;
        }
    }
    ink
}

// 字符范围沿用 Pith 的乱码检查。
pub(crate) fn text_quality(text: &str, garbled_min_fraction: f64) -> (usize, bool) {
    let (mut total, mut bad) = (0, 0);
    for c in text.chars().filter(|c| !c.is_whitespace()) {
        total += 1;
        if c == '\u{fffd}' || c.is_control() || ('\u{e000}'..='\u{f8ff}').contains(&c) {
            bad += 1;
        }
    }
    (
        total,
        total > 0 && (bad as f64 / total as f64) > garbled_min_fraction,
    )
}

#[cfg(test)]
mod tests {
    use super::{glyph_ink, text_quality};

    #[test]
    fn glyph_ink_counts_small_blobs_outside_the_text_layer_only() {
        let width = 400;
        let mut gray = vec![255u8; width * 100];
        let mut paint = |x0: usize, y0: usize, w: usize, h: usize| {
            for y in y0..y0 + h {
                gray[y * width + x0..y * width + x0 + w].fill(0);
            }
        };
        paint(10, 10, 4, 6); // 像字：24 个像素
        paint(30, 10, 4, 6); // 像字，但在文字层的框里
        paint(60, 10, 1, 2); // 噪点
        paint(100, 10, 200, 30); // 大块：图、照片
        let mut covered = vec![false; gray.len()];
        for y in 8..20 {
            covered[y * width + 28..y * width + 36].fill(true);
        }
        assert_eq!(glyph_ink(&gray, width, &covered), 24);
    }

    #[test]
    fn text_quality_uses_pith_character_classes_and_strict_threshold() {
        assert_eq!(text_quality("字 a b c \u{fffd}\n", 0.20), (5, false));
        assert_eq!(text_quality("字 \u{e000} \u{1}", 0.20), (3, true));
        assert_eq!(text_quality("\t\n", 0.20), (0, false));
    }
}
