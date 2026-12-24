//! DirectWrite sends glyphs in shaped runs. Logical UTF-8 order, not the
//! left-to-right traversal used by the painter, defines a cursor or a split.
use super::*;

/// Advance edges of one DirectWrite cluster (independent of ink overhang).
#[derive(Clone, Copy, Debug)]
pub struct BidiCluster {
    /// First UTF-8 byte, inclusive.
    pub start: usize,
    /// Last UTF-8 byte, exclusive.
    pub end: usize,
    /// Position preceding the cluster in logical order.
    pub leading: Pixels,
    /// Position following the cluster in logical order.
    pub trailing: Pixels,
    /// Index of the visual row in a wrapped layout.
    pub row: usize,
}

impl BidiCluster {
    pub(super) fn left(&self) -> Pixels {
        self.leading.min(self.trailing)
    }

    pub(super) fn right(&self) -> Pixels {
        self.leading.max(self.trailing)
    }

    fn shift(&mut self, by: Pixels) {
        self.leading += by;
        self.trailing += by;
    }
}

pub(super) fn containing(clusters: &[BidiCluster], index: usize) -> Option<&BidiCluster> {
    clusters.get(clusters.partition_point(|c| c.end <= index))
}

pub(super) fn caret(clusters: &[BidiCluster], index: usize) -> Pixels {
    if let Some(cluster) = containing(clusters, index) {
        cluster.leading
    } else {
        clusters.last().map_or(px(0.), |c| c.trailing)
    }
}

pub(super) fn closest(clusters: &[BidiCluster], x: Pixels) -> usize {
    clusters
        .iter()
        .flat_map(|c| [(c.leading, c.start), (c.trailing, c.end)])
        .min_by_key(|(edge, _)| (*edge - x).abs())
        .map_or(0, |(_, index)| index)
}

impl LineLayout {
    /// A logical selection can span disjoint intervals on the same visual row.
    pub fn bidi_selection(&self, bytes: Range<usize>) -> Option<Vec<Range<Pixels>>> {
        let clusters = self.bidi_clusters.as_deref()?;
        let mut intervals: Vec<_> = clusters
            .iter()
            .filter(|c| c.start < bytes.end && c.end > bytes.start && !bytes.is_empty())
            .map(|c| c.left()..c.right())
            .collect();
        intervals.sort_by_key(|r| r.start);
        let mut merged: Vec<Range<Pixels>> = Vec::new();
        for range in intervals {
            if let Some(last) = merged.last_mut()
                && range.start <= last.end + px(0.01)
            {
                last.end = last.end.max(range.end);
            } else {
                merged.push(range);
            }
        }
        Some(merged)
    }

    // Partition by logical offsets, pack by visual advance, and apply the same
    // translation to every glyph in a cluster. Never split a mark from its base.
    pub(super) fn bidi_pieces(&self, clusters: &[BidiCluster], breaks: &[usize]) -> Vec<Self> {
        let mut starts = Vec::with_capacity(breaks.len() + 2);
        starts.push(0);
        starts.extend_from_slice(breaks);
        starts.push(self.len);
        let mut pieces: Vec<_> = starts
            .windows(2)
            .map(|pair| LineLayout {
                font_size: self.font_size,
                ascent: self.ascent,
                descent: self.descent,
                len: pair[1] - pair[0],
                ..Default::default()
            })
            .collect();
        let mut visual: Vec<_> = (0..clusters.len()).collect();
        visual.sort_by_key(|&i| clusters[i].left());
        let mut offsets = vec![px(0.); clusters.len()];
        let row = |index: usize| breaks.partition_point(|cut| *cut <= index);
        for i in visual {
            let cluster = clusters[i];
            let piece = &mut pieces[row(cluster.start)];
            offsets[i] = piece.width - cluster.left();
            piece.width += cluster.right() - cluster.left();
        }
        for run in &self.runs {
            for g in &run.glyphs {
                let r = row(g.index);
                let piece = &mut pieces[r];
                let i = clusters.partition_point(|c| c.end <= g.index);
                let Some(&shift) = offsets.get(i) else {
                    continue;
                };
                if piece
                    .runs
                    .last()
                    .is_none_or(|last| last.font_id != run.font_id)
                {
                    piece.runs.push(ShapedRun {
                        font_id: run.font_id,
                        glyphs: Vec::new(),
                    });
                }
                let mut glyph = g.clone();
                glyph.position.x += shift;
                glyph.index -= starts[r];
                piece.runs.last_mut().unwrap().glyphs.push(glyph);
            }
        }
        let mut mapped = clusters.iter().copied().zip(offsets).peekable();
        for (r, piece) in pieces.iter_mut().enumerate() {
            let mut local = Vec::new();
            while let Some((mut c, shift)) = mapped.next_if(|(c, _)| c.start < starts[r + 1]) {
                c.start -= starts[r];
                c.end = (c.end - starts[r]).min(piece.len);
                c.shift(shift);
                c.row = 0;
                local.push(c);
            }
            if !local.is_empty() {
                piece.bidi_clusters = Some(local.into());
            }
        }
        pieces
    }
}

impl LineLayout {
    // A visual traversal of a complete Arabic paragraph starts at its *last*
    // word. Choose the breaks in logical order, then paint each row visually.
    pub(super) fn wrap_bidi(
        self: &Arc<Self>,
        clusters: &[BidiCluster],
        text: &str,
        width: Pixels,
        max_lines: Option<usize>,
    ) -> (Arc<Self>, SmallVec<[WrapBoundary; 1]>) {
        let mut breaks = Vec::new();
        let mut row_start = 0;
        let mut advance = px(0.);
        let mut candidate = None;
        let mut after_space = false;
        for c in clusters {
            let ch = text[c.start..].chars().next().unwrap_or(' ');
            if c.start > row_start
                && !ch.is_whitespace()
                && (after_space || !LineWrapper::is_word_char(ch))
            {
                candidate = Some((c.start, advance));
            }
            let size = c.right() - c.left();
            if c.start > row_start && advance + size > width {
                if max_lines.is_some_and(|n| breaks.len() >= n.saturating_sub(1)) {
                    break;
                }
                let (cut, used) = candidate
                    .take()
                    .filter(|&(_, used)| advance - used + size <= width)
                    .unwrap_or((c.start, advance));
                breaks.push(cut);
                advance -= used;
                row_start = cut;
            }
            advance += size;
            after_space = ch.is_whitespace();
        }
        if breaks.is_empty() {
            return (self.clone(), SmallVec::new());
        }
        let mut layout = LineLayout {
            font_size: self.font_size,
            ascent: self.ascent,
            descent: self.descent,
            len: self.len,
            ..Default::default()
        };
        let mut all = Vec::with_capacity(clusters.len());
        let mut boundaries = SmallVec::new();
        let mut offset = 0;
        for (row, piece) in self.bidi_pieces(clusters, &breaks).into_iter().enumerate() {
            if row > 0 {
                boundaries.push(WrapBoundary {
                    run_ix: layout.runs.len(),
                    glyph_ix: 0,
                });
            }
            for mut run in piece.runs {
                for glyph in &mut run.glyphs {
                    glyph.index += offset;
                    glyph.position.x += layout.width;
                }
                layout.runs.push(run);
            }
            if let Some(local) = piece.bidi_clusters {
                for mut c in local.iter().copied() {
                    c.start += offset;
                    c.end += offset;
                    c.row = row;
                    c.shift(layout.width);
                    all.push(c);
                }
            }
            layout.width += piece.width;
            offset += piece.len;
        }
        layout.bidi_clusters = Some(all.into());
        (Arc::new(layout), boundaries)
    }
}

fn row_bounds(clusters: &[BidiCluster], row: usize) -> (&[BidiCluster], Pixels, Pixels) {
    let start = clusters.partition_point(|c| c.row < row);
    let end = clusters.partition_point(|c| c.row <= row);
    let line = &clusters[start..end];
    let left = line.iter().map(BidiCluster::left).min().unwrap_or_default();
    let right = line
        .iter()
        .map(BidiCluster::right)
        .max()
        .unwrap_or_default();
    (line, left, right)
}

pub(super) fn hit(
    clusters: &[BidiCluster],
    row: usize,
    x: Pixels,
    nearest: bool,
) -> Result<usize, usize> {
    let (line, left, right) = row_bounds(clusters, row);
    let x = x + left;
    if x < left || x >= right {
        Err(closest(line, x))
    } else if nearest {
        Ok(closest(line, x))
    } else {
        line.iter()
            .find(|c| c.left() <= x && x < c.right())
            .map(|c| c.start)
            .ok_or_else(|| closest(line, x))
    }
}

pub(super) fn position(
    clusters: &[BidiCluster],
    index: usize,
    height: Pixels,
) -> Option<Point<Pixels>> {
    let last = clusters.last()?;
    if index > last.end {
        return None;
    }
    let row = containing(clusters, index).unwrap_or(last).row;
    let (line, left, _) = row_bounds(clusters, row);
    Some(point(caret(line, index) - left, height * row))
}
