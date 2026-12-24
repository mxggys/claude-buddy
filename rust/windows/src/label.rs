//! Sprechblasen und Namensschild: mit Direct2D und DirectWrite (Farb-Emojis) direkt in den Bildpuffer des Fensters.

use buddy_core::screen::LabelBox;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE, D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_METRICS, DWriteCreateFactory, IDWriteFactory, IDWriteTextLayout,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{GdiFlush, HDC};
use windows::core::{HSTRING, Result};
use windows_numerics::{Matrix3x2, Vector2};

pub struct Labels {
    d2d: ID2D1Factory,
    dw: IDWriteFactory,
    target: Option<ID2D1DCRenderTarget>,
}

fn color(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

impl Labels {
    pub fn new() -> Option<Labels> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).ok()?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok()?;
            Some(Labels { d2d, dw, target: None })
        }
    }

    fn layout(&self, text: &str, font: &str, bold: bool, size: f32) -> Result<(IDWriteTextLayout, f32)> {
        unsafe {
            let weight = if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL };
            let format = self.dw.CreateTextFormat(
                &HSTRING::from(font),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                &HSTRING::from("de-de"),
            )?;
            let wide: Vec<u16> = text.encode_utf16().collect();
            let layout = self.dw.CreateTextLayout(&wide, &format, 4000.0, size * 3.0)?;
            let mut m = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut m)?;
            Ok((layout, m.widthIncludingTrailingWhitespace))
        }
    }

    /// in den Puffer `dc` (w×h Pixel, vormultipliziertes BGRA) zeichnen
    pub fn draw(&mut self, dc: HDC, w: i32, h: i32, b: &LabelBox) -> Result<()> {
        unsafe {
            if self.target.is_none() {
                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    usage: D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE,
                    minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
                };
                self.target = Some(self.d2d.CreateDCRenderTarget(&props)?);
            }
            let target = self.target.as_ref().expect("Ziel");
            let _ = GdiFlush();
            target.BindDC(dc, &RECT { left: 0, top: 0, right: w, bottom: h })?;
            target.BeginDraw();
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let result = self.paint(b);
            let end = target.EndDraw(None, None);
            if end.is_err() {
                // Gerät verloren o. Ä.: beim nächsten Mal neu anlegen
                self.target = None;
            }
            result.and(end)
        }
    }

    fn paint(&self, b: &LabelBox) -> Result<()> {
        let target = self.target.as_ref().expect("Ziel");
        let fs = b.font as f32;
        let h = b.height as f32;
        let a = b.alpha as f32;
        unsafe {
            let (layout, tw) =
                if b.symbol { self.layout(&b.text, "Segoe UI Emoji", false, fs)? } else { self.layout(&b.text, "Segoe UI", true, fs)? };
            layout.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            if b.sign {
                // Pausen-Schild: helles Schild mit dunklem Rand, darunter ein Stiel
                let px = (h / 12.0).round().max(1.0);
                let w = (tw + px * 10.0).round();
                let (x, y) = ((b.cx as f32 - w / 2.0).round(), (b.cy as f32 - h / 2.0).round());
                let fill = target.CreateSolidColorBrush(&color(1.0, 0xf7 as f32 / 255.0, 0xe0 as f32 / 255.0, a), None)?;
                let line = target.CreateSolidColorBrush(&color(0x3a as f32 / 255.0, 0x2b as f32 / 255.0, 0x26 as f32 / 255.0, a), None)?;
                let rect = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h };
                target.FillRectangle(&rect, &fill);
                target.DrawRectangle(&rect, &line, px, None);
                let stick = D2D_RECT_F {
                    left: (x + w / 2.0 - px).round(),
                    top: y + h,
                    right: (x + w / 2.0 + px).round(),
                    bottom: y + h + (h * 0.33).round(),
                };
                target.FillRectangle(&stick, &fill);
                layout.SetMaxWidth(w)?;
                layout.SetMaxHeight(h)?;
                target.DrawTextLayout(Vector2 { X: x, Y: y + 1.0 }, &layout, &line, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
            } else if b.symbol {
                let w = (fs * 1.9).max(tw + fs * 0.9);
                let p = b.pop as f32;
                target.SetTransform(&Matrix3x2 { M11: p, M12: 0.0, M21: 0.0, M22: p, M31: b.cx as f32, M32: b.cy as f32 });
                let fill = target.CreateSolidColorBrush(&color(1.0, 252.0 / 255.0, 246.0 / 255.0, 0.95 * a), None)?;
                let line = target.CreateSolidColorBrush(&color(24.0 / 255.0, 20.0 / 255.0, 26.0 / 255.0, 0.55 * a), None)?;
                let shape = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: -w / 2.0, top: -h / 2.0, right: w / 2.0, bottom: h / 2.0 },
                    radiusX: h / 2.0,
                    radiusY: h / 2.0,
                };
                let tail = self.d2d.CreatePathGeometry()?;
                let sink = tail.Open()?;
                sink.BeginFigure(Vector2 { X: -w * 0.18, Y: h / 2.0 - 1.0 }, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(Vector2 { X: -w * 0.3, Y: h / 2.0 + fs * 0.45 });
                sink.AddLine(Vector2 { X: -w * 0.02, Y: h / 2.0 - 1.0 });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close()?;
                let stroke = 1.5 * (fs / 16.0).max(1.0);
                target.FillRoundedRectangle(&shape, &fill);
                target.FillGeometry(&tail, &fill, None);
                target.DrawRoundedRectangle(&shape, &line, stroke, None);
                target.DrawGeometry(&tail, &line, stroke, None);
                let ink = target.CreateSolidColorBrush(&color(0x1b as f32 / 255.0, 0x1b as f32 / 255.0, 0x1b as f32 / 255.0, a), None)?;
                layout.SetMaxWidth(w)?;
                layout.SetMaxHeight(h)?;
                target.DrawTextLayout(Vector2 { X: -w / 2.0, Y: -h / 2.0 + 1.0 }, &layout, &ink, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
                target.SetTransform(&Matrix3x2::identity());
            } else if b.ink {
                // dunkle fette Schrift ohne Schild
                let w = (tw + fs).round();
                let (x, y) = ((b.cx as f32 - w / 2.0).round(), (b.cy as f32 - h / 2.0).round());
                let ink = target.CreateSolidColorBrush(&color(0x2a as f32 / 255.0, 0x2c as f32 / 255.0, 0x33 as f32 / 255.0, a), None)?;
                layout.SetMaxWidth(w)?;
                layout.SetMaxHeight(h)?;
                target.DrawTextLayout(Vector2 { X: x, Y: y }, &layout, &ink, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
            } else if b.score || b.flash || b.light {
                // Korb: Spielstand auf dunklem Schild, „Korb!“ in Gelb ohne Schild
                let w = (tw + fs * 1.1).round();
                let (x, y) = ((b.cx as f32 - w / 2.0).round(), (b.cy as f32 - h / 2.0).round());
                if b.score {
                    let fill = target.CreateSolidColorBrush(&color(20.0 / 255.0, 20.0 / 255.0, 26.0 / 255.0, 0.75 * a), None)?;
                    target.FillRectangle(&D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h }, &fill);
                }
                let ink = if b.flash {
                    target.CreateSolidColorBrush(&color(1.0, 0xd0 as f32 / 255.0, 0x4a as f32 / 255.0, a), None)?
                } else {
                    target.CreateSolidColorBrush(&color(1.0, 1.0, 1.0, a), None)?
                };
                layout.SetMaxWidth(w)?;
                layout.SetMaxHeight(h)?;
                target.DrawTextLayout(Vector2 { X: x, Y: y }, &layout, &ink, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
            } else {
                let w = (tw + fs).round();
                let (x, y) = ((b.cx as f32 - w / 2.0).round(), (b.cy as f32 - h / 2.0).round());
                let fill = target.CreateSolidColorBrush(&color(24.0 / 255.0, 20.0 / 255.0, 26.0 / 255.0, 0.78 * a), None)?;
                let shape =
                    D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h }, radiusX: h / 2.0, radiusY: h / 2.0 };
                target.FillRoundedRectangle(&shape, &fill);
                let ink = target.CreateSolidColorBrush(&color(1.0, 250.0 / 255.0, 240.0 / 255.0, a), None)?;
                layout.SetMaxWidth(w)?;
                layout.SetMaxHeight(h)?;
                target.DrawTextLayout(Vector2 { X: x, Y: y + 1.0 }, &layout, &ink, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
            }
        }
        Ok(())
    }
}
