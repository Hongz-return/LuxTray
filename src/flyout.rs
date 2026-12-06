use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, Ellipse, EndPaint, FillRect, InvalidateRect, LineTo,
    MoveToEx, RoundRect, SelectObject, SetBkMode, SetBrushOrgEx, SetStretchBltMode, SetTextAlign,
    SetTextColor, StretchBlt, TextOutW, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
    DEFAULT_PITCH, FF_DONTCARE, FW_MEDIUM, FW_NORMAL, FW_SEMIBOLD, HALFTONE, HDC, HFONT,
    OUT_TT_PRECIS, PAINTSTRUCT, PS_NULL, PS_SOLID, SRCCOPY, TA_LEFT, TA_RIGHT, TRANSPARENT,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetClientRect, GetSystemMetrics, LoadCursorW, MoveWindow,
    RegisterClassExW, SetForegroundWindow, SetWindowPos, ShowWindow, CS_DROPSHADOW, CS_HREDRAW,
    CS_VREDRAW, CW_USEDEFAULT, HWND_TOPMOST, IDC_ARROW, SM_CXSCREEN, SM_CYSCREEN, SWP_SHOWWINDOW,
    SW_HIDE, SW_SHOW, WM_CLOSE, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_PAINT, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::app;
use crate::monitors::Backend;

pub const CLASS: windows::core::PCWSTR = w!("LuxTrayFlyout");
const WM_MOUSELEAVE: u32 = 0x02A3;

#[derive(Clone, Copy)]
pub(crate) struct Theme {
    pub bg: COLORREF,
    pub card_hover: COLORREF,
    pub divider: COLORREF,
    pub border: COLORREF,
    pub text: COLORREF,
    pub muted: COLORREF,
    pub track: COLORREF,
    pub accent: COLORREF,
    pub dim_accent: COLORREF,
    pub thumb: COLORREF,
    pub is_dark: bool,
}

impl Theme {
    pub(crate) fn current() -> Self {
        Self::for_mode(!system_light())
    }

    pub(crate) fn for_mode(dark: bool) -> Self {
        if !dark {
            Self {
                bg: rgb(250, 250, 252),
                card_hover: rgb(240, 242, 246),
                divider: rgb(228, 231, 237),
                border: rgb(214, 219, 228),
                text: rgb(20, 24, 31),
                muted: rgb(104, 112, 126),
                track: rgb(216, 221, 230),
                accent: rgb(245, 158, 11),
                dim_accent: rgb(59, 130, 246),
                thumb: rgb(255, 255, 255),
                is_dark: false,
            }
        } else {
            Self {
                bg: rgb(32, 34, 39),
                card_hover: rgb(44, 47, 54),
                divider: rgb(52, 56, 65),
                border: rgb(62, 66, 76),
                text: rgb(244, 245, 247),
                muted: rgb(156, 163, 175),
                track: rgb(68, 72, 82),
                accent: rgb(251, 191, 36),
                dim_accent: rgb(96, 165, 250),
                thumb: rgb(255, 255, 255),
                is_dark: true,
            }
        }
    }
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | ((g as u32) << 8) | ((b as u32) << 16))
}

fn system_light() -> bool {
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let mut data = 0u32;
    let mut size = 4u32;
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut _ as *mut _),
            Some(&mut size),
        )
        .is_ok()
        {
            data != 0
        } else {
            false
        }
    }
}

pub fn register_class() {
    unsafe {
        let hinstance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW,
            lpfnWndProc: Some(flyout_proc),
            hInstance: hinstance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
    }
}

pub fn create() -> windows::core::Result<HWND> {
    unsafe {
        let hinstance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)?;
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS,
            w!("LuxTray"),
            WS_POPUP,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            356,
            160,
            None,
            None,
            Some(hinstance.into()),
            None,
        )?;
        apply_dwm_chrome(hwnd, Theme::current());
        Ok(hwnd)
    }
}

fn apply_dwm_chrome(hwnd: HWND, theme: Theme) {
    unsafe {
        let pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &pref as *const _ as *const _,
            std::mem::size_of_val(&pref) as u32,
        );
        let dark: i32 = if theme.is_dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            std::mem::size_of_val(&dark) as u32,
        );
        let border = theme.border.0;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border as *const _ as *const _,
            std::mem::size_of_val(&border) as u32,
        );
    }
}

pub fn hide(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

pub fn is_visible(hwnd: HWND) -> bool {
    unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd).as_bool() }
}

pub fn show_near(hwnd: HWND, tray_rect: RECT, rows: usize) {
    unsafe {
        let theme = Theme::current();
        apply_dwm_chrome(hwnd, theme);
        let dpi = GetDpiForWindow(hwnd).max(96);
        let scale = |v: i32| v * dpi as i32 / 96;
        let width = scale(356);
        let header = scale(48);
        let row_h = scale(62);
        let footer = scale(34);
        let height = header + scale(8) + row_h * rows.max(1) as i32 + scale(8) + footer;

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let tray_ok = (tray_rect.right - tray_rect.left).abs() > 4
            && (tray_rect.bottom - tray_rect.top).abs() > 4;

        let mut x;
        let mut y;
        if tray_ok {
            x = (tray_rect.left + tray_rect.right) / 2 - width / 2;
            y = tray_rect.top - height - scale(10);
            if y < scale(8) {
                y = tray_rect.bottom + scale(10);
            }
        } else {
            x = (screen_w - width) / 2;
            y = (screen_h - height) / 2;
        }
        x = x.clamp(scale(8), (screen_w - width - scale(8)).max(scale(8)));
        y = y.clamp(scale(8), (screen_h - height - scale(8)).max(scale(8)));

        let _ = MoveWindow(hwnd, x, y, width, height, true);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            width,
            height,
            SWP_SHOWWINDOW,
        );
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

struct RowHit {
    index: usize, // 0 = all, 1.. = monitor
    card: RECT,
    track: RECT,
}

fn layout_rows(rc: RECT, dpi: u32, n_monitors: usize) -> Vec<RowHit> {
    let scale = |v: i32| v * dpi as i32 / 96;
    let header_end = scale(56);
    let row_h = scale(62);
    let margin_x = scale(12);
    let inner_pad_x = scale(12);
    let mut hits = Vec::new();
    let rows = n_monitors + 1;
    for i in 0..rows {
        let top = header_end + i as i32 * row_h;
        let card = RECT {
            left: margin_x,
            top: top + scale(2),
            right: rc.right - margin_x,
            bottom: top + row_h - scale(2),
        };
        let track = RECT {
            left: card.left + inner_pad_x,
            top: card.top + scale(36),
            right: card.right - inner_pad_x,
            bottom: card.top + scale(42),
        };
        hits.push(RowHit {
            index: i,
            card,
            track,
        });
    }
    hits
}

fn level_from_x(track: RECT, x: i32) -> i16 {
    let w = (track.right - track.left).max(1);
    let t = (x - track.left).clamp(0, w) as f32 / w as f32;
    let span = (crate::monitors::LEVEL_MAX - crate::monitors::LEVEL_MIN) as f32;
    let v = crate::monitors::LEVEL_MIN as f32 + t * span;
    v.round().clamp(
        crate::monitors::LEVEL_MIN as f32,
        crate::monitors::LEVEL_MAX as f32,
    ) as i16
}

fn hit_row_at(hits: &[RowHit], x: i32, y: i32) -> Option<usize> {
    hits.iter()
        .find(|h| x >= h.card.left && x <= h.card.right && y >= h.card.top && y <= h.card.bottom)
        .map(|h| h.index)
}

unsafe extern "system" fn flyout_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            app::with_app(hwnd, |app| {
                let x = (lparam.0 as i16) as i32;
                let y = ((lparam.0 >> 16) as i16) as i32;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let dpi = GetDpiForWindow(hwnd).max(96);
                let hits = layout_rows(rc, dpi, app.monitors.len());
                for hit in hits {
                    if y >= hit.card.top
                        && y <= hit.card.bottom
                        && x >= hit.card.left
                        && x <= hit.card.right
                    {
                        app.drag_row = Some(hit.index);
                        app.hover_row = Some(hit.index);
                        let level = level_from_x(hit.track, x);
                        app.apply_slider(hit.index, level);
                        let _ = SetCapture(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        break;
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            app::with_app(hwnd, |app| {
                let x = (lparam.0 as i16) as i32;
                let y = ((lparam.0 >> 16) as i16) as i32;
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let dpi = GetDpiForWindow(hwnd).max(96);
                let hits = layout_rows(rc, dpi, app.monitors.len());

                if let Some(idx) = app.drag_row {
                    if let Some(hit) = hits.into_iter().find(|h| h.index == idx) {
                        let level = level_from_x(hit.track, x);
                        app.apply_slider(idx, level);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                } else {
                    let next_hover = hit_row_at(&hits, x, y);
                    if next_hover != app.hover_row {
                        app.hover_row = next_hover;
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            app::with_app(hwnd, |app| {
                if app.drag_row.is_some() {
                    app.drag_row = None;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            });
            let _ = ReleaseCapture();
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            app::with_app(hwnd, |app| {
                app.drag_row = None;
                if app.hover_row.take().is_some() {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            });
            let _ = ReleaseCapture();
            LRESULT(0)
        }
        WM_CLOSE => {
            hide(hwnd);
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            app::with_app(hwnd, |app| {
                let delta = (wparam.0 >> 16) as i16;
                let step = app.config.step as i16;
                let d = if delta > 0 { step } else { -step };
                app.offset_all(d);
                let _ = InvalidateRect(Some(hwnd), None, false);
            });
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn paint(hwnd: HWND) {
    let _ = app::with_app(hwnd, |app| paint_inner(hwnd, app));
}

pub(crate) struct RowDisplay {
    pub title: String,
    pub subtitle: &'static str,
    pub level: i16,
}

pub(crate) fn paint_to_dc(
    hdc: HDC,
    rc: RECT,
    dpi: u32,
    rows: &[RowDisplay],
    hover_row: Option<usize>,
    drag_row: Option<usize>,
    empty_monitors: bool,
) {
    paint_to_dc_with_theme(
        hdc,
        rc,
        dpi,
        Theme::current(),
        rows,
        hover_row,
        drag_row,
        empty_monitors,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_to_dc_with_theme(
    hdc: HDC,
    rc: RECT,
    dpi: u32,
    theme: Theme,
    rows: &[RowDisplay],
    hover_row: Option<usize>,
    drag_row: Option<usize>,
    empty_monitors: bool,
) {
    unsafe {
        let scale = |v: i32| v * dpi as i32 / 96;
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);

        // 1x offscreen buffer for flicker-free composition + crisp ClearType text
        let mem_dc = CreateCompatibleDC(Some(hdc));
        let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
        let old_mem_bmp = SelectObject(mem_dc, mem_bmp.into());

        // 2x supersampled buffer for anti-aliased rounded pills, circles & icon rays
        let hi_w = w * 2;
        let hi_h = h * 2;
        let hi_dc = CreateCompatibleDC(Some(hdc));
        let hi_bmp = CreateCompatibleBitmap(hdc, hi_w, hi_h);
        let old_hi_bmp = SelectObject(hi_dc, hi_bmp.into());

        let bg_brush = CreateSolidBrush(theme.bg);
        let hi_rc = RECT {
            left: 0,
            top: 0,
            right: hi_w,
            bottom: hi_h,
        };
        FillRect(hi_dc, &hi_rc, bg_brush);

        // Header divider & Footer divider at 2x
        let div_brush = CreateSolidBrush(theme.divider);
        let header_div = RECT {
            left: 0,
            top: scale(48) * 2,
            right: hi_w,
            bottom: scale(48) * 2 + 2,
        };
        FillRect(hi_dc, &header_div, div_brush);

        let footer_top = h - scale(34);
        let footer_div = RECT {
            left: 0,
            top: footer_top * 2,
            right: hi_w,
            bottom: footer_top * 2 + 2,
        };
        FillRect(hi_dc, &footer_div, div_brush);
        let _ = DeleteObject(div_brush.into());

        // Sun glyph in header at 2x
        draw_sun_glyph(
            hi_dc,
            scale(24) * 2,
            scale(24) * 2,
            scale(5) * 2,
            theme.accent,
        );

        // Row geometry at 2x
        let n_monitors = rows.len().saturating_sub(1);
        let hits = layout_rows(rc, dpi, n_monitors);
        let span = (crate::monitors::LEVEL_MAX - crate::monitors::LEVEL_MIN) as i32;

        for (row, hit) in rows.iter().zip(hits.iter()) {
            let is_active = drag_row == Some(hit.index);
            let is_hover = hover_row == Some(hit.index) || is_active;

            if is_hover {
                draw_round_rect(
                    hi_dc,
                    RECT {
                        left: hit.card.left * 2,
                        top: hit.card.top * 2,
                        right: hit.card.right * 2,
                        bottom: hit.card.bottom * 2,
                    },
                    scale(10) * 2,
                    theme.card_hover,
                    None,
                );
            }

            let tl = hit.track.left * 2;
            let tt = hit.track.top * 2;
            let tr = hit.track.right * 2;
            let tb = hit.track.bottom * 2;
            let th = (tb - tt).max(2);
            let tw = (tr - tl).max(2);

            // Track background pill
            draw_round_rect(
                hi_dc,
                RECT {
                    left: tl,
                    top: tt,
                    right: tr,
                    bottom: tb,
                },
                th,
                theme.track,
                None,
            );

            // Zero position & active level position
            let zero_x = tl + tw * (-crate::monitors::LEVEL_MIN) as i32 / span.max(1);
            let pos = (row.level - crate::monitors::LEVEL_MIN) as i32;
            let thumb_x = tl + tw * pos / span.max(1);

            let is_dim = row.level < 0;
            let fill_color = if is_dim {
                theme.dim_accent
            } else {
                theme.accent
            };

            if row.level >= 0 {
                if thumb_x > zero_x + 2 {
                    draw_round_rect(
                        hi_dc,
                        RECT {
                            left: zero_x,
                            top: tt,
                            right: thumb_x,
                            bottom: tb,
                        },
                        th,
                        fill_color,
                        None,
                    );
                }
            } else if thumb_x < zero_x - 2 {
                draw_round_rect(
                    hi_dc,
                    RECT {
                        left: thumb_x,
                        top: tt,
                        right: zero_x,
                        bottom: tb,
                    },
                    th,
                    fill_color,
                    None,
                );
            }

            // Subtle zero-point notch
            let notch_brush = CreateSolidBrush(theme.muted);
            let notch = RECT {
                left: zero_x - 1,
                top: tt - 4,
                right: zero_x + 1,
                bottom: tb + 4,
            };
            FillRect(hi_dc, &notch, notch_brush);
            let _ = DeleteObject(notch_brush.into());

            // Circular thumb
            let cy = (tt + tb) / 2;
            let r = if is_active || is_hover {
                scale(8) * 2
            } else {
                scale(7) * 2
            };
            draw_circle(hi_dc, thumb_x, cy, r, theme.thumb, Some((fill_color, 3)));
            draw_circle(hi_dc, thumb_x, cy, scale(3) * 2, fill_color, None);
        }

        // Downsample 2x shapes onto 1x memory DC
        let _ = SetStretchBltMode(mem_dc, HALFTONE);
        let _ = SetBrushOrgEx(mem_dc, 0, 0, None);
        let _ = StretchBlt(mem_dc, 0, 0, w, h, Some(hi_dc), 0, 0, hi_w, hi_h, SRCCOPY);

        // Draw crisp 1x ClearType text on mem_dc
        let title_font = make_font(scale(14), FW_SEMIBOLD.0 as i32);
        let label_font = make_font(scale(13), FW_MEDIUM.0 as i32);
        let sub_font = make_font(scale(11), FW_NORMAL.0 as i32);
        let old_font = SelectObject(mem_dc, title_font.into());
        SetBkMode(mem_dc, TRANSPARENT);

        SetTextColor(mem_dc, theme.text);
        let _ = SetTextAlign(mem_dc, TA_LEFT);
        text_out(mem_dc, scale(40), scale(14), "亮度");

        let any_dim = rows.iter().any(|r| r.level < 0);
        SelectObject(mem_dc, sub_font.into());
        SetTextColor(
            mem_dc,
            if any_dim {
                theme.dim_accent
            } else {
                theme.muted
            },
        );
        let _ = SetTextAlign(mem_dc, TA_RIGHT);
        text_out(
            mem_dc,
            w - scale(16),
            scale(16),
            if any_dim {
                "软件压暗生效中"
            } else {
                "低于 0 软件压暗"
            },
        );

        for (row, hit) in rows.iter().zip(hits.iter()) {
            let label_y = hit.card.top + scale(9);
            let _ = SetTextAlign(mem_dc, TA_LEFT);
            SelectObject(mem_dc, label_font.into());
            SetTextColor(mem_dc, theme.text);
            let title: String = row.title.chars().take(20).collect();
            text_out(mem_dc, hit.card.left + scale(12), label_y, &title);

            // Subtle backend subtitle right after or below title? Keep clean inline on right of pct or muted
            let _ = SetTextAlign(mem_dc, TA_RIGHT);
            let pct_text = if row.level < 0 {
                format!("压暗 {}%", -row.level)
            } else {
                format!("{}%", row.level)
            };
            SetTextColor(
                mem_dc,
                if row.level < 0 {
                    theme.dim_accent
                } else {
                    theme.text
                },
            );
            text_out(mem_dc, hit.card.right - scale(12), label_y, &pct_text);

            SelectObject(mem_dc, sub_font.into());
            SetTextColor(mem_dc, theme.muted);
            let pct_offset = if row.level < 0 { scale(66) } else { scale(44) };
            text_out(
                mem_dc,
                hit.card.right - scale(12) - pct_offset,
                label_y + scale(1),
                row.subtitle,
            );
        }

        if empty_monitors {
            let _ = SetTextAlign(mem_dc, TA_LEFT);
            SelectObject(mem_dc, sub_font.into());
            SetTextColor(mem_dc, theme.muted);
            text_out(
                mem_dc,
                scale(24),
                footer_top - scale(20),
                "未检测到硬件显示器，请在 OSD 中开启 DDC/CI",
            );
        }

        // Footer hint
        let _ = SetTextAlign(mem_dc, TA_LEFT);
        SelectObject(mem_dc, sub_font.into());
        SetTextColor(mem_dc, theme.muted);
        text_out(
            mem_dc,
            scale(16),
            footer_top + scale(9),
            "滚轮微调 · Ctrl+Alt+↑/↓ · 右键托盘更多",
        );

        // Blit complete frame to window DC
        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem_dc), 0, 0, SRCCOPY);

        SelectObject(mem_dc, old_font);
        SelectObject(mem_dc, old_mem_bmp);
        SelectObject(hi_dc, old_hi_bmp);
        let _ = DeleteObject(title_font.into());
        let _ = DeleteObject(label_font.into());
        let _ = DeleteObject(sub_font.into());
        let _ = DeleteObject(bg_brush.into());
        let _ = DeleteObject(mem_bmp.into());
        let _ = DeleteObject(hi_bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = DeleteDC(hi_dc);
    }
}

fn paint_inner(hwnd: HWND, app: &crate::app::App) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let dpi = GetDpiForWindow(hwnd).max(96);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);

        let rows: Vec<RowDisplay> = {
            let avg = if app.monitors.is_empty() {
                0
            } else {
                (app.monitors.iter().map(|m| m.current as i32).sum::<i32>()
                    / app.monitors.len() as i32) as i16
            };
            let mut list = vec![RowDisplay {
                title: "全部显示器".to_string(),
                subtitle: "同步",
                level: avg,
            }];
            for m in &app.monitors {
                let subtitle = match m.backend {
                    Backend::Ddc { .. } => "DDC/CI",
                    Backend::Wmi { .. } => "WMI",
                };
                list.push(RowDisplay {
                    title: m.name.clone(),
                    subtitle,
                    level: m.current,
                });
            }
            list
        };

        paint_to_dc(
            hdc,
            rc,
            dpi,
            &rows,
            app.hover_row,
            app.drag_row,
            app.monitors.is_empty(),
        );
        let _ = EndPaint(hwnd, &ps);
    }
}

unsafe fn draw_round_rect(
    hdc: HDC,
    rect: RECT,
    radius: i32,
    fill: COLORREF,
    stroke: Option<(COLORREF, i32)>,
) {
    let br = CreateSolidBrush(fill);
    let pen = match stroke {
        Some((c, w)) => CreatePen(PS_SOLID, w, c),
        None => CreatePen(PS_NULL, 0, COLORREF(0)),
    };
    let old_br = SelectObject(hdc, br.into());
    let old_pen = SelectObject(hdc, pen.into());
    let _ = RoundRect(
        hdc,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        radius,
        radius,
    );
    SelectObject(hdc, old_br);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(br.into());
    let _ = DeleteObject(pen.into());
}

unsafe fn draw_circle(
    hdc: HDC,
    cx: i32,
    cy: i32,
    r: i32,
    fill: COLORREF,
    stroke: Option<(COLORREF, i32)>,
) {
    let br = CreateSolidBrush(fill);
    let pen = match stroke {
        Some((c, w)) => CreatePen(PS_SOLID, w, c),
        None => CreatePen(PS_NULL, 0, COLORREF(0)),
    };
    let old_br = SelectObject(hdc, br.into());
    let old_pen = SelectObject(hdc, pen.into());
    let _ = Ellipse(hdc, cx - r, cy - r, cx + r, cy + r);
    SelectObject(hdc, old_br);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(br.into());
    let _ = DeleteObject(pen.into());
}

unsafe fn draw_sun_glyph(hdc: HDC, cx: i32, cy: i32, r: i32, color: COLORREF) {
    draw_circle(hdc, cx, cy, r, color, None);
    let pen = CreatePen(PS_SOLID, 3, color);
    let old_pen = SelectObject(hdc, pen.into());
    let inner = (r as f32 * 1.45) as i32;
    let outer = (r as f32 * 2.05) as i32;
    for i in 0..8 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let (s, c) = ang.sin_cos();
        let x1 = cx + (c * inner as f32).round() as i32;
        let y1 = cy + (s * inner as f32).round() as i32;
        let x2 = cx + (c * outer as f32).round() as i32;
        let y2 = cy + (s * outer as f32).round() as i32;
        let _ = MoveToEx(hdc, x1, y1, None);
        let _ = LineTo(hdc, x2, y2);
    }
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(pen.into());
}

fn make_font(px: i32, weight: i32) -> HFONT {
    unsafe {
        CreateFontW(
            -px,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_TT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH.0 as u32 | FF_DONTCARE.0 as u32,
            w!("Segoe UI"),
        )
    }
}

fn text_out(hdc: HDC, x: i32, y: i32, s: &str) {
    let wide: Vec<u16> = s.encode_utf16().collect();
    unsafe {
        let _ = TextOutW(hdc, x, y, &wide);
    }
}

#[cfg(test)]
mod tests {
    use super::{hit_row_at, layout_rows, level_from_x};
    use crate::monitors::{LEVEL_MAX, LEVEL_MIN};
    use windows::Win32::Foundation::RECT;

    fn track(left: i32, right: i32) -> RECT {
        RECT {
            left,
            top: 0,
            right,
            bottom: 10,
        }
    }

    #[test]
    fn level_from_x_ends() {
        let t = track(0, 150);
        assert_eq!(level_from_x(t, 0), LEVEL_MIN);
        assert_eq!(level_from_x(t, 150), LEVEL_MAX);
        assert_eq!(level_from_x(t, -10), LEVEL_MIN);
        assert_eq!(level_from_x(t, 999), LEVEL_MAX);
    }

    #[test]
    fn level_from_x_zero_at_one_third() {
        let t = track(0, 150);
        assert_eq!(level_from_x(t, 50), 0);
    }

    #[test]
    fn layout_rows_tracks_inside_cards() {
        let rc = RECT {
            left: 0,
            top: 0,
            right: 356,
            bottom: 240,
        };
        let hits = layout_rows(rc, 96, 2);
        assert_eq!(hits.len(), 3);
        assert_eq!(hit_row_at(&hits, 100, hits[1].card.top + 10), Some(1));
        assert_eq!(hit_row_at(&hits, 100, 10), None);
    }

    #[test]
    #[ignore]
    fn render_flyout_preview() {
        use windows::Win32::Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
            SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        };
        let rows = [
            super::RowDisplay {
                title: "全部显示器".into(),
                subtitle: "同步",
                level: 65,
            },
            super::RowDisplay {
                title: "DELL U2723QE".into(),
                subtitle: "DDC/CI",
                level: 78,
            },
            super::RowDisplay {
                title: "内置显示器".into(),
                subtitle: "WMI",
                level: -20,
            },
        ];
        let dpi = 144u32;
        let scale = |v: i32| v * dpi as i32 / 96;
        let w = scale(356);
        let h = scale(48 + 8 + 62 * 3 + 8 + 34);
        let rc = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        let out_dir = std::env::temp_dir();

        for (dark, name) in [(false, "luxtray-light.bmp"), (true, "luxtray-dark.bmp")] {
            unsafe {
                let screen = GetDC(None);
                let dc = CreateCompatibleDC(Some(screen));
                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w,
                        biHeight: -h,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
                let bmp = CreateDIBSection(Some(screen), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
                    .unwrap();
                let old = SelectObject(dc, bmp.into());
                super::paint_to_dc_with_theme(
                    dc,
                    rc,
                    dpi,
                    super::Theme::for_mode(dark),
                    &rows,
                    Some(1),
                    None,
                    false,
                );
                let byte_len = (w * h * 4) as usize;
                let pixels = std::slice::from_raw_parts(bits as *const u8, byte_len);
                let mut file_bytes = Vec::with_capacity(54 + byte_len);
                let file_size = (54 + byte_len) as u32;
                file_bytes.extend_from_slice(b"BM");
                file_bytes.extend_from_slice(&file_size.to_le_bytes());
                file_bytes.extend_from_slice(&0u32.to_le_bytes());
                file_bytes.extend_from_slice(&54u32.to_le_bytes());
                file_bytes.extend_from_slice(&40u32.to_le_bytes());
                file_bytes.extend_from_slice(&w.to_le_bytes());
                file_bytes.extend_from_slice(&(-h).to_le_bytes());
                file_bytes.extend_from_slice(&1u16.to_le_bytes());
                file_bytes.extend_from_slice(&32u16.to_le_bytes());
                file_bytes.extend_from_slice(&0u32.to_le_bytes());
                file_bytes.extend_from_slice(&(byte_len as u32).to_le_bytes());
                file_bytes.extend_from_slice(&[0u8; 16]);
                file_bytes.extend_from_slice(pixels);
                std::fs::write(out_dir.join(name), file_bytes).unwrap();
                SelectObject(dc, old);
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(dc);
                ReleaseDC(None, screen);
            }
        }
    }
}
