//! Ship the glyphs Liquid calls directly, including in debug builds moved to
//! another machine. GPUI Kit can still resolve its internal component assets.
use gpui_kit::{AssetSource, Image, ImageFormat, SharedString};
use std::{
    borrow::Cow,
    sync::{Arc, LazyLock},
};

gpui_kit::assets::icon_assets!(
    Glyphs,
    [
        Activity,
        ArrowDown,
        ArrowDownToLine,
        ArrowLeft,
        ArrowRight,
        ArrowUp,
        Ban,
        Calendar,
        ChartNoAxesCombined,
        Check,
        ChevronDown,
        ChevronLeft,
        ChevronRight,
        CircleAlert,
        CircleCheck,
        CircleDashed,
        CircleUser,
        ClipboardPaste,
        Close,
        Command,
        Download,
        File,
        FileArchive,
        FileBox,
        FileText,
        FileVideoCamera,
        Files,
        FolderOpen,
        Gauge,
        Globe,
        Image,
        Info,
        Keyboard,
        Layers,
        LayoutDashboard,
        LibraryBig,
        Link2,
        ListFilter,
        ListMusic,
        ListOrdered,
        Music,
        Network,
        Package,
        Pause,
        Play,
        Plus,
        Radio,
        RefreshCw,
        RotateCw,
        Search,
        Settings,
        ShieldCheck,
        SlidersHorizontal,
        Square,
        SquareCheck,
        Trash,
        Workflow,
    ]
);

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        match Glyphs.load(path)? {
            Some(glyph) => Ok(Some(glyph)),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        let mut icons = gpui_kit::assets::Assets.list(path)?;
        icons.extend(Glyphs.list(path)?);
        icons.sort_unstable();
        icons.dedup();
        Ok(icons)
    }
}

fn vector(svg: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, svg.to_vec()))
}

pub static LOGO: LazyLock<Arc<Image>> =
    LazyLock::new(|| vector(include_bytes!("../../../design/liquid.svg")));
pub static TRAY: LazyLock<Arc<Image>> =
    LazyLock::new(|| vector(include_bytes!("../../../design/tray.svg")));

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::assets::IconName;

    #[test]
    fn catalog_and_destructive_actions_have_embedded_vectors() {
        for glyph in [
            IconName::Plus,
            IconName::FileText,
            IconName::Square,
            IconName::Play,
            IconName::Pause,
            IconName::CircleCheck,
            IconName::Settings,
            IconName::Globe,
            IconName::Trash,
        ] {
            let path = glyph.path();
            let bytes = Glyphs.load(&path).unwrap().unwrap();
            assert!(bytes.starts_with(b"<svg"), "{path}");
        }
    }
}
