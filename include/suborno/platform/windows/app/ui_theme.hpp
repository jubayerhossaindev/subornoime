#pragma once

// Shared visual system for the Suborno desktop shell (settings window,

// about dialog, floating topbar, on-screen keyboard, menus, candidate

// window). The dark values are the measured reference palette

// documented in docs/design/SUBORNO_REFERENCE_DESIGN_SPEC.md; the

// implementation is an independent clean-room Win32 rendering of that

// specification. The light theme is Suborno's own palette, tuned for the

// same accent hue at light-surface contrast.

//

// Token model (three tiers, mirroring the design-system token hierarchy):

//   primitive   — the literal RGB values in suborno_dark / suborno_light

//   semantic    — the named ThemePalette roles + the theme_*() accessors

//                 below; every drawn surface reads ONLY through these

//   component   — per-surface geometry constants (topbar pill, menu item,

//                 OSK keys) which reference the shared ui::metrics scale

// where they overlap.

//

// Contrast floors (WCAG AA): primary/secondary text >= 4.5:1 against its

// surface in BOTH themes; non-text boundaries (borders, focus rings,

// icons) >= 3:1; text drawn on accent fills uses theme_on_accent() against

// theme_accent_fill(), chosen per theme to stay >= 4.5:1. When Windows High

// Contrast is active the palette is derived from the system colors instead

// (see system_color_palette()), so accessibility modes keep working.

#include <Windows.h>
#include <algorithm>
#include <cwchar>
#include <filesystem>
#include <map>
#include <string>
#include <utility>

#include "suborno/core/ui_strings.hpp"

namespace suborno::platform::windows::app::ui {

// One named theme. `theme_id` values match the settings schema

/// (suborno-dark | suborno-light | system).

struct ThemePalette {
    /// Surfaces

    COLORREF surface = 0;  ///< window/page/menu background

    COLORREF surface_card = 0;  ///< inset settings/content panel

    COLORREF surface_topbar = 0;  ///< topbar pill background

    COLORREF surface_raised = 0;  ///< selected pill / resting control face

    COLORREF surface_hover = 0;  ///< hover state

    COLORREF surface_pressed = 0;  ///< pressed state (deeper than hover)

    /// Text

    COLORREF text = 0;  ///< primary text

    COLORREF text_inactive = 0;  ///< secondary text / captions (>= 4.5:1)

    /// Accent family

    COLORREF accent = 0;  ///< focus outlines, icons, non-text accent (>= 3:1)

    COLORREF accent_fill = 0;  ///< text-bearing accent fills (>= 4.5:1 with on_accent)

    COLORREF accent_hover = 0;  ///< hover face of accent-filled controls

    COLORREF on_accent = 0;  ///< text/glyphs drawn on accent_fill

    COLORREF accent_warm = 0;  ///< the reference topbar wrench glyph (brand accent)

    /// Boundaries

    COLORREF separator = 0;  ///< separators / outlines

    COLORREF control_border = 0;  ///< checkbox box, dropdown edge, slider handle (>= 3:1)

    COLORREF track = 0;  ///< slider unfilled track

    COLORREF focus = 0;  ///< keyboard focus ring

    /// Status colors (always paired with text — never color alone)

    COLORREF success = 0;  ///< enabled / healthy states

    COLORREF warning = 0;  ///< attention states (disabled IME)

    COLORREF error = 0;  ///< failure states (reserved; errors use native dialogs)

    COLORREF information = 0;  ///< informational accents (alias of accent)
};

// BanglaIME's ten native Win32 themes, mapped into Suborno's semantic
// token model. The reference values are retained; status and focus tokens
// are added without changing the shared visual identity.
constexpr ThemePalette make_banglaime_palette(COLORREF window,
                                                COLORREF card,
                                                COLORREF surface,
                                                COLORREF hover,
                                                COLORREF active,
                                                COLORREF accent,
                                                COLORREF accent_text,
                                                COLORREF border,
                                                COLORREF subtle_border,
                                                COLORREF text,
                                                COLORREF text_secondary,
                                                COLORREF checkbox_bg,
                                                COLORREF checkbox_border,
                                                COLORREF checkbox_tick,
                                                COLORREF slider_track,
                                                COLORREF slider_thumb,
                                                COLORREF wrench,
                                                bool dark) noexcept {
    return ThemePalette{
        .surface = window,
        .surface_card = card,
        .surface_topbar = window,
        .surface_raised = surface,
        .surface_hover = hover,
        .surface_pressed = active,
        .text = text,
        .text_inactive = text_secondary,
        .accent = accent,
        .accent_fill = accent,
        .accent_hover = accent,
        .on_accent = accent_text,
        .accent_warm = wrench,
        .separator = subtle_border,
        .control_border = border,
        .track = slider_track,
        .focus = accent,
        .success = dark ? RGB(108, 203, 95) : RGB(14, 122, 14),
        .warning = dark ? RGB(252, 169, 56) : RGB(154, 91, 0),
        .error = dark ? RGB(241, 112, 122) : RGB(177, 14, 14),
        .information = accent,
    };
}

// Default = BanglaIME's Borno Default palette.
constexpr ThemePalette suborno_dark = make_banglaime_palette(
    RGB(32, 32, 32), RGB(38, 38, 38), RGB(46, 46, 46), RGB(62, 62, 62),
    RGB(68, 68, 68), RGB(66, 133, 244), RGB(255, 255, 255), RGB(72, 72, 72),
    RGB(52, 52, 52), RGB(244, 244, 245), RGB(168, 168, 174), RGB(38, 38, 38),
    RGB(98, 98, 102), RGB(244, 244, 245), RGB(56, 56, 58), RGB(248, 248, 250),
    RGB(230, 106, 44), true);

constexpr ThemePalette suborno_air = make_banglaime_palette(
    RGB(30, 36, 46), RGB(37, 45, 58), RGB(46, 56, 72), RGB(60, 74, 94),
    RGB(68, 84, 106), RGB(79, 163, 247), RGB(255, 255, 255), RGB(76, 92, 114),
    RGB(54, 66, 84), RGB(240, 245, 252), RGB(166, 180, 198), RGB(38, 46, 60),
    RGB(96, 114, 140), RGB(240, 245, 252), RGB(62, 76, 96), RGB(244, 248, 255),
    RGB(240, 128, 64), true);

constexpr ThemePalette suborno_blue = make_banglaime_palette(
    RGB(20, 30, 50), RGB(26, 40, 66), RGB(34, 52, 86), RGB(46, 70, 114),
    RGB(54, 82, 132), RGB(59, 130, 246), RGB(255, 255, 255), RGB(64, 92, 140),
    RGB(44, 66, 104), RGB(240, 246, 255), RGB(164, 184, 214), RGB(28, 42, 70),
    RGB(82, 116, 170), RGB(240, 246, 255), RGB(48, 72, 116), RGB(245, 249, 255),
    RGB(245, 130, 58), true);

constexpr ThemePalette suborno_classic = make_banglaime_palette(
    RGB(40, 42, 44), RGB(48, 50, 53), RGB(58, 60, 64), RGB(74, 76, 82),
    RGB(82, 85, 90), RGB(38, 166, 154), RGB(255, 255, 255), RGB(88, 92, 96),
    RGB(66, 68, 72), RGB(242, 244, 246), RGB(176, 180, 184), RGB(48, 50, 53),
    RGB(112, 116, 122), RGB(242, 244, 246), RGB(72, 75, 80), RGB(248, 250, 252),
    RGB(235, 114, 52), true);

constexpr ThemePalette suborno_cream = make_banglaime_palette(
    RGB(246, 241, 231), RGB(253, 250, 243), RGB(241, 234, 220), RGB(229, 220, 202),
    RGB(220, 210, 190), RGB(66, 133, 244), RGB(255, 255, 255), RGB(206, 196, 176),
    RGB(224, 216, 200), RGB(42, 36, 30), RGB(114, 104, 92), RGB(255, 253, 249),
    RGB(172, 160, 140), RGB(42, 36, 30), RGB(212, 202, 184), RGB(66, 133, 244),
    RGB(216, 94, 34), false);

constexpr ThemePalette suborno_glass = make_banglaime_palette(
    RGB(24, 27, 34), RGB(31, 35, 44), RGB(40, 45, 56), RGB(54, 61, 76),
    RGB(62, 70, 88), RGB(56, 189, 248), RGB(16, 24, 36), RGB(72, 82, 102),
    RGB(48, 55, 68), RGB(242, 246, 252), RGB(164, 174, 190), RGB(32, 37, 47),
    RGB(88, 98, 120), RGB(242, 246, 252), RGB(54, 62, 78), RGB(245, 248, 255),
    RGB(240, 120, 56), true);

constexpr ThemePalette suborno_light = make_banglaime_palette(
    RGB(243, 244, 246), RGB(255, 255, 255), RGB(236, 238, 242), RGB(224, 228, 234),
    RGB(214, 220, 228), RGB(59, 130, 246), RGB(255, 255, 255), RGB(208, 212, 220),
    RGB(226, 230, 236), RGB(24, 24, 27), RGB(100, 108, 118), RGB(255, 255, 255),
    RGB(168, 174, 184), RGB(24, 24, 27), RGB(212, 216, 224), RGB(59, 130, 246),
    RGB(220, 96, 36), false);

constexpr ThemePalette suborno_mist = make_banglaime_palette(
    RGB(234, 240, 246), RGB(247, 250, 253), RGB(225, 233, 242), RGB(210, 222, 234),
    RGB(198, 212, 228), RGB(37, 99, 235), RGB(255, 255, 255), RGB(194, 206, 220),
    RGB(216, 226, 236), RGB(26, 36, 48), RGB(96, 112, 130), RGB(248, 251, 254),
    RGB(156, 172, 190), RGB(26, 36, 48), RGB(200, 212, 226), RGB(37, 99, 235),
    RGB(220, 98, 38), false);

constexpr ThemePalette suborno_pearl = make_banglaime_palette(
    RGB(248, 247, 245), RGB(255, 255, 255), RGB(240, 238, 234), RGB(228, 225, 220),
    RGB(218, 214, 208), RGB(79, 109, 245), RGB(255, 255, 255), RGB(214, 210, 204),
    RGB(232, 229, 224), RGB(32, 30, 28), RGB(112, 108, 102), RGB(255, 255, 255),
    RGB(178, 174, 168), RGB(32, 30, 28), RGB(218, 214, 208), RGB(79, 109, 245),
    RGB(224, 98, 40), false);

constexpr ThemePalette suborno_silk = make_banglaime_palette(
    RGB(36, 33, 44), RGB(45, 41, 55), RGB(56, 51, 68), RGB(72, 66, 88),
    RGB(82, 75, 100), RGB(129, 140, 248), RGB(255, 255, 255), RGB(86, 78, 104),
    RGB(64, 58, 78), RGB(244, 242, 250), RGB(178, 172, 196), RGB(46, 42, 56),
    RGB(108, 98, 130), RGB(244, 242, 250), RGB(70, 64, 86), RGB(248, 246, 255),
    RGB(238, 118, 56), true);

// Palette built from the active Windows High Contrast system colors. Custom

// surfaces keep their layout but render with the user's accessibility

// scheme: text/status colors collapse to full-contrast system colors and

/// color-coded states keep their meaning through the existing text labels.

inline ThemePalette system_color_palette() noexcept {
    ThemePalette palette{};
    const COLORREF window = ::GetSysColor(COLOR_WINDOW);
    const COLORREF window_text = ::GetSysColor(COLOR_WINDOWTEXT);
    const COLORREF highlight = ::GetSysColor(COLOR_HIGHLIGHT);
    const COLORREF highlight_text = ::GetSysColor(COLOR_HIGHLIGHTTEXT);
    palette.surface = window;
    palette.surface_card = ::GetSysColor(COLOR_3DFACE);
    palette.surface_topbar = window;
    palette.surface_raised = ::GetSysColor(COLOR_3DFACE);
    palette.surface_hover = ::GetSysColor(COLOR_3DFACE);
    palette.surface_pressed = ::GetSysColor(COLOR_3DSHADOW);
    palette.text = window_text;
    // High Contrast: never dim text; announcements rely on labels anyway.

    palette.text_inactive = window_text;
    palette.accent = highlight;
    palette.accent_fill = highlight;
    palette.accent_hover = highlight;
    palette.on_accent = highlight_text;
    palette.accent_warm = highlight;
    palette.separator = ::GetSysColor(COLOR_3DSHADOW);
    palette.control_border = window_text;
    palette.track = ::GetSysColor(COLOR_3DFACE);
    palette.focus = highlight;
    // Color alone never carries meaning (the status line also says

    // enabled/disabled in words), so full-contrast text is correct here.

    palette.success = window_text;
    palette.warning = window_text;
    palette.error = window_text;
    palette.information = window_text;
    return palette;
}

/// True when a Windows High Contrast scheme is active.

inline bool high_contrast_active() noexcept {
    HIGHCONTRASTW info{};
    info.cbSize = sizeof(info);
    if (::SystemParametersInfoW(SPI_GETHIGHCONTRAST, sizeof(info), &info, 0) == FALSE) {
        return false;
    }
    return (info.dwFlags & HCF_HIGHCONTRASTON) != 0;
}

// Resolves the Windows "system theme preference" (Settings > Personalization

// > Colors > Choose your default app mode). Registry value AppsUseLightTheme:

// 1 = light apps, 0 = dark apps; a missing value falls back to dark, which

/// matches the default theme of this application.

inline bool windows_app_light_theme() noexcept {
    DWORD light = 0;
    DWORD size = sizeof(light);
    if (::RegGetValueW(HKEY_CURRENT_USER,
                       L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
                       L"AppsUseLightTheme",
                       RRF_RT_REG_DWORD,
                       nullptr,
                       &light,
                       &size)
        == ERROR_SUCCESS) {
        return light != 0;
    }
    return false;
}

// Storage slot for the active theme pointer. Kept as a separate inline

/// function so set_active_theme stays exception-free and header-inline.

inline const ThemePalette*& palette_slot() noexcept {
    static const ThemePalette* slot = &suborno_dark;
    return slot;
}

// The active theme for the whole process. The desktop shell sets it from the

// saved settings at startup and whenever the user saves a new theme; every

// custom-drawn surface reads tokens through the accessors below so a theme

/// switch repaints everything uniformly. Defaults to dark (the reference look).

inline const ThemePalette& active_theme_palette() noexcept {
    return *palette_slot();
}

// The last theme id handed to set_active_theme ("suborno-dark" initially —

// the shell's default). Kept so the theme can be re-resolved when Windows

// itself changes: High Contrast toggled on/off, or the light/dark app-mode

/// preference switched while the shell is running.

inline std::wstring& active_theme_id() noexcept {
    static std::wstring stored = L"suborno-dark";
    return stored;
}

// Recognized theme ids: "suborno-dark", "suborno-light" and "system"

// (follow the Windows app-mode preference). When Windows High Contrast is

// active it wins over every saved theme so accessibility schemes always

/// render; the saved value is untouched and resumes when HC is turned off.

inline void set_active_theme(const std::wstring& theme_id) noexcept {
    active_theme_id() = theme_id;
    if (high_contrast_active()) {
        static ThemePalette high_contrast = system_color_palette();
        high_contrast = system_color_palette();  ///< re-read live system colors
        palette_slot() = &high_contrast;
        return;
    }

    const ThemePalette* selected = &suborno_dark;
    if (theme_id == L"suborno-air") {
        selected = &suborno_air;
    } else if (theme_id == L"suborno-blue") {
        selected = &suborno_blue;
    } else if (theme_id == L"suborno-classic") {
        selected = &suborno_classic;
    } else if (theme_id == L"suborno-cream") {
        selected = &suborno_cream;
    } else if (theme_id == L"suborno-glass") {
        selected = &suborno_glass;
    } else if (theme_id == L"suborno-light") {
        selected = &suborno_light;
    } else if (theme_id == L"suborno-mist") {
        selected = &suborno_mist;
    } else if (theme_id == L"suborno-pearl") {
        selected = &suborno_pearl;
    } else if (theme_id == L"suborno-silk") {
        selected = &suborno_silk;
    } else if (theme_id == L"system") {
        selected = windows_app_light_theme() ? &suborno_light : &suborno_dark;
    }
    palette_slot() = selected;
}

// Re-runs set_active_theme with the remembered theme id. Call this on

// WM_THEMECHANGED from every live surface; the palette is process-global,

/// so one call re-derives it everywhere and each window repaints itself.

inline void refresh_active_theme() noexcept {
    set_active_theme(active_theme_id());
}

/// Token accessors — the single read path for every drawn surface.

inline COLORREF theme_surface() noexcept {
    return active_theme_palette().surface;
}
inline COLORREF theme_surface_card() noexcept {
    return active_theme_palette().surface_card;
}
inline COLORREF theme_surface_topbar() noexcept {
    return active_theme_palette().surface_topbar;
}
inline COLORREF theme_surface_raised() noexcept {
    return active_theme_palette().surface_raised;
}
inline COLORREF theme_surface_hover() noexcept {
    return active_theme_palette().surface_hover;
}
inline COLORREF theme_surface_pressed() noexcept {
    return active_theme_palette().surface_pressed;
}
inline COLORREF theme_text() noexcept {
    return active_theme_palette().text;
}
inline COLORREF theme_text_inactive() noexcept {
    return active_theme_palette().text_inactive;
}
inline COLORREF theme_accent() noexcept {
    return active_theme_palette().accent;
}
inline COLORREF theme_accent_fill() noexcept {
    return active_theme_palette().accent_fill;
}
inline COLORREF theme_accent_hover() noexcept {
    return active_theme_palette().accent_hover;
}
inline COLORREF theme_on_accent() noexcept {
    return active_theme_palette().on_accent;
}
inline COLORREF theme_accent_warm() noexcept {
    return active_theme_palette().accent_warm;
}
inline COLORREF theme_separator() noexcept {
    return active_theme_palette().separator;
}
inline COLORREF theme_control_border() noexcept {
    return active_theme_palette().control_border;
}
inline COLORREF theme_track() noexcept {
    return active_theme_palette().track;
}
inline COLORREF theme_focus() noexcept {
    return active_theme_palette().focus;
}
inline COLORREF theme_success() noexcept {
    return active_theme_palette().success;
}
inline COLORREF theme_warning() noexcept {
    return active_theme_palette().warning;
}
inline COLORREF theme_error() noexcept {
    return active_theme_palette().error;
}
inline COLORREF theme_information() noexcept {
    return active_theme_palette().information;
}

// Shared spacing scale (96-DPI design pixels). 4/8 grid with section tiers;

/// new layout code should use these instead of bare literals.

namespace spacing {
constexpr int xs = 4;  ///< icon/control inner gaps

constexpr int sm = 8;  ///< control-to-control

constexpr int md = 12;  ///< label-to-control, pill insets

constexpr int lg = 16;  ///< grouped rows

constexpr int xl = 24;  ///< between related groups

constexpr int section = 32;  ///< before a new section

constexpr int page = 48;  ///< page margins

}  // namespace spacing

// Shared component geometry (96-DPI design pixels) for the controls that

/// repeat across surfaces.

namespace metrics {
constexpr int checkbox_height = 24;
// Buttons, dropdowns and the settings footer actions share one height so

/// controls on the same page align ("control heights move together").

constexpr int button_height = 34;
constexpr int dropdown_height = 34;
constexpr int menu_item_height = 28;
constexpr int slider_row_height = 24;
constexpr int icon_size = 16;
constexpr int radius_small = 4;  ///< menu item pills, focus rects

constexpr int radius_medium = 6;  ///< buttons, dropdowns, inputs

constexpr int radius_large = 8;  ///< sidebar pills, panels

constexpr int radius_pill = 10;  ///< topbar pill, OSK

}  // namespace metrics

/// Scales a 96-DPI design pixel measurement to a window's DPI.

inline int scaled(UINT dpi, int pixels) noexcept {
    return pixels * static_cast<int>(dpi) / 96;
}

// Resolves the DPI of a window (Windows 10 1607+ GetDpiForWindow) with a

/// legacy GDI fallback; returns the primary-display DPI for nullptr.

inline UINT system_dpi_for(HWND window) noexcept {
    using GetDpiForWindowFn = UINT(WINAPI*)(HWND);
    static const GetDpiForWindowFn get_dpi_for_window = []() -> GetDpiForWindowFn {
        const HMODULE user32 = ::GetModuleHandleW(L"user32.dll");
        return user32 == nullptr ? nullptr
                                 : reinterpret_cast<GetDpiForWindowFn>(
                                       ::GetProcAddress(user32, "GetDpiForWindow"));
    }();
    if (get_dpi_for_window != nullptr && window != nullptr) {
        const UINT dpi = get_dpi_for_window(window);
        if (dpi != 0) {
            return dpi;
        }
    }
    if (HDC device_context = ::GetDC(nullptr); device_context != nullptr) {
        const UINT dpi = static_cast<UINT>(::GetDeviceCaps(device_context, LOGPIXELSY));
        ::ReleaseDC(nullptr, device_context);
        if (dpi != 0) {
            return dpi;
        }
    }
    return 96;
}

// Caps a fixed-layout window's design DPI so the whole window fits inside a

// monitor work area with a small margin. The shell's dialogs use absolute

// 96-DPI design coordinates scaled by one DPI factor; scaling purely by the

// system DPI overflows short screens (the 620-px settings window measures

// 775 device px on a 768-tall laptop at 125% and 1240 px on 1080p at 200%,

// pushing Save/Cancel off-screen). The returned DPI never exceeds the

// requested one and never drops below 96 — below the authored design size a

/// fixed layout cannot render meaningfully anyway.

inline UINT dpi_fitting(const RECT& work_area,
                        int design_width,
                        int design_height,
                        UINT requested_dpi) noexcept {
    const LONG area_width = work_area.right - work_area.left;
    const LONG area_height = work_area.bottom - work_area.top;
    UINT fitted = requested_dpi;
    if (design_height > 0 && area_height > 0) {
        const UINT by_height = static_cast<UINT>(area_height * 92L * 96L / (100L * design_height));
        fitted = fitted < by_height ? fitted : by_height;
    }
    if (design_width > 0 && area_width > 0) {
        const UINT by_width = static_cast<UINT>(area_width * 92L * 96L / (100L * design_width));
        fitted = fitted < by_width ? fitted : by_width;
    }
    return fitted < 96U ? 96U : fitted;
}

// Per-process UI font family applied by create_message_font(). Empty = the

// OS default (Segoe UI message font). The desktop shell sets it from the

// saved settings at startup and whenever the font changes; every window that

/// (re)creates its message font afterwards picks the family up.

inline std::wstring& ui_font_family() noexcept {
    static std::wstring family;
    return family;
}

inline void set_ui_font_family(const wchar_t* family) noexcept {
    ui_font_family().assign(family == nullptr ? L"" : family);
}

// Per-user message font (Segoe UI by default, or the configured UI font

/// family), used for body text on every surface.

inline HFONT create_message_font() noexcept {
    NONCLIENTMETRICSW metrics{};
    metrics.cbSize = sizeof(metrics);
    if (::SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof(metrics), &metrics, 0) != FALSE) {
        const std::wstring& family = ui_font_family();
        if (!family.empty() && family.size() < LF_FACESIZE) {
            ::wcsncpy_s(
                metrics.lfMessageFont.lfFaceName, LF_FACESIZE, family.c_str(), family.size());
        }
        return ::CreateFontIndirectW(&metrics.lfMessageFont);
    }
    return nullptr;
}

// Typography scale (96-DPI design px, all on the configured UI family):

//   heading 20 — window titles (settings, about)

//   title   16 — page/section emphasis

//   message  — the system message font size, body text

///   caption 12 — descriptions, secondary hints, status notes

inline HFONT create_heading_font(UINT dpi) noexcept {
    NONCLIENTMETRICSW metrics{};
    metrics.cbSize = sizeof(metrics);
    if (::SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof(metrics), &metrics, 0) == FALSE) {
        return nullptr;
    }
    metrics.lfMessageFont.lfHeight = -scaled(dpi, 20);
    metrics.lfMessageFont.lfWeight = FW_SEMIBOLD;
    return ::CreateFontIndirectW(&metrics.lfMessageFont);
}

inline HFONT create_title_font(UINT dpi) noexcept {
    NONCLIENTMETRICSW metrics{};
    metrics.cbSize = sizeof(metrics);
    if (::SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof(metrics), &metrics, 0) == FALSE) {
        return nullptr;
    }
    metrics.lfMessageFont.lfHeight = -scaled(dpi, 16);
    metrics.lfMessageFont.lfWeight = FW_SEMIBOLD;
    return ::CreateFontIndirectW(&metrics.lfMessageFont);
}

inline HFONT create_caption_font(UINT dpi) noexcept {
    NONCLIENTMETRICSW metrics{};
    metrics.cbSize = sizeof(metrics);
    if (::SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof(metrics), &metrics, 0) == FALSE) {
        return nullptr;
    }
    metrics.lfMessageFont.lfHeight = -scaled(dpi, 12);
    metrics.lfMessageFont.lfWeight = FW_NORMAL;
    return ::CreateFontIndirectW(&metrics.lfMessageFont);
}

// Fills an axis-aligned rounded rectangle with a solid color. Region-free:

// a NULL-pen RoundRect paints the same geometry as the previous

// CreateRoundRectRgn+FillRgn pair without allocating a GDI region per call

/// (fill_rounded runs 10-30 times per paint on the busier surfaces).

inline void fill_rounded(HDC device_context, RECT rect, COLORREF color, int radius) noexcept {
    HBRUSH brush = ::CreateSolidBrush(color);
    if (brush == nullptr) {
        return;
    }
    const HGDIOBJ previous_brush = ::SelectObject(device_context, brush);
    const HGDIOBJ previous_pen = ::SelectObject(device_context, ::GetStockObject(NULL_PEN));
    if (radius > 0) {
        /// Clamp so the corner ellipse never exceeds the rectangle.

        const int max_radius =
            static_cast<int>(std::min(rect.right - rect.left, rect.bottom - rect.top) / 2);
        if (max_radius > 0) {
            const int clamped = radius < max_radius ? radius : max_radius;
            ::RoundRect(
                device_context, rect.left, rect.top, rect.right, rect.bottom, clamped, clamped);
        } else {
            ::FillRect(device_context, &rect, brush);
        }
    } else {
        ::FillRect(device_context, &rect, brush);
    }
    ::SelectObject(device_context, previous_pen);
    ::SelectObject(device_context, previous_brush);
    ::DeleteObject(brush);
}

/// Outlines an axis-aligned rounded rectangle with a solid color.

inline void frame_rounded(HDC device_context, RECT rect, COLORREF color, int radius) noexcept {
    HPEN pen = ::CreatePen(PS_SOLID, 1, color);
    if (pen == nullptr) {
        return;
    }
    const HGDIOBJ previous = ::SelectObject(device_context, pen);
    const HGDIOBJ previous_brush = ::SelectObject(device_context, ::GetStockObject(NULL_BRUSH));
    ::RoundRect(device_context, rect.left, rect.top, rect.right, rect.bottom, radius, radius);
    ::SelectObject(device_context, previous_brush);
    ::SelectObject(device_context, previous);
    ::DeleteObject(pen);
}

/// Single-line theme-aware text helper.

inline void draw_text(HDC device_context,
                      const wchar_t* text,
                      RECT rect,
                      COLORREF color,
                      UINT flags = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX) noexcept {
    const COLORREF previous = ::SetTextColor(device_context, color);
    ::SetBkMode(device_context, TRANSPARENT);
    ::DrawTextW(device_context, text, -1, &rect, flags);
    ::SetTextColor(device_context, previous);
}

// Applies a rounded-corner window region so frameless dark windows match

/// the reference dialog silhouette.

inline void apply_rounded_region(HWND window, int width, int height, int radius) noexcept {
    HRGN region = ::CreateRoundRectRgn(0, 0, width + 1, height + 1, radius, radius);
    if (region != nullptr) {
        // On success the system owns the region handle; never delete it.

        ::SetWindowRgn(window, region, TRUE);
    }
}

// Modern window treatment for the frameless shell windows. On Windows 11

// (build 22000+) the system rounds the corners itself through the

// documented DWM attribute DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND —

// crisper anti-aliased corners than a hand-cut region, and they

// automatically square off when the window is maximized or snapped, exactly

// like native windows. On Windows 10 the attribute does not exist, the call

// fails, and the hand-cut rounded region (Win10-era fallback) is applied

// instead. Returns true when DWM handled the corners (no region wanted).

/// dwmapi.dll is loaded dynamically so no import dependency is added.

inline bool apply_window_treatment(HWND window, int width, int height, int radius) noexcept {
    using DwmSetWindowAttributeFn = LONG(WINAPI*)(HWND, DWORD, const void*, DWORD);
    static const DwmSetWindowAttributeFn set_attribute = []() -> DwmSetWindowAttributeFn {
        const HMODULE dwmapi = ::LoadLibraryW(L"dwmapi.dll");
        return dwmapi == nullptr ? nullptr
                                 : reinterpret_cast<DwmSetWindowAttributeFn>(
                                       ::GetProcAddress(dwmapi, "DwmSetWindowAttribute"));
    }();
    if (set_attribute != nullptr) {
        constexpr DWORD dwmwa_window_corner_preference = 33;  ///< DWMWA_WINDOW_CORNER_PREFERENCE

        constexpr DWORD dwmwcp_round = 2;  ///< DWMWCP_ROUND

        const DWORD preference = dwmwcp_round;
        if (set_attribute(window, dwmwa_window_corner_preference, &preference, sizeof(preference))
            == 0) {
            return true;
        }
    }
    apply_rounded_region(window, width, height, radius);
    return false;
}

// Fluent System Icons draw strokes with rounded ends and joins; the shell's

// hand-drawn glyphs (close X, wrench, checkmark) match that convention

// through a geometric pen with round caps. Cosmetic pens (width 0) cannot

/// carry end caps, so the width is clamped to >= 1.

inline HPEN create_round_pen(int width, COLORREF color) noexcept {
    LOGBRUSH brush{};
    brush.lbStyle = BS_SOLID;
    brush.lbColor = color;
    const DWORD clamped = width < 1 ? 1 : static_cast<DWORD>(width);
    return ::ExtCreatePen(
        PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_ROUND | PS_JOIN_ROUND, clamped, &brush, 0, nullptr);
}

// ---- Localized UI text (the single read path for every drawn surface) ----

// Converts UTF-8 (the storage format of data/i18n/*/ui.json) to UTF-16 for

/// Win32 text APIs. Returns an empty string for invalid input.

inline std::wstring utf8_to_wide(const std::string& text) noexcept {
    if (text.empty()) {
        return {};
    }
    const int count = ::MultiByteToWideChar(
        CP_UTF8, MB_ERR_INVALID_CHARS, text.data(), static_cast<int>(text.size()), nullptr, 0);
    if (count <= 0) {
        return {};
    }
    std::wstring wide(static_cast<std::size_t>(count), L'\0');
    const int written = ::MultiByteToWideChar(CP_UTF8,
                                              MB_ERR_INVALID_CHARS,
                                              text.data(),
                                              static_cast<int>(text.size()),
                                              wide.data(),
                                              count);
    if (written != count) {
        return {};
    }
    return wide;
}

// The localized text for `key`, falling back to the compiled English

// `fallback` when data/i18n carries no value for it (missing file, missing

// key, or an unparsable file). Results are cached per key: the locale table

// changes only through load_ui_strings(), which clears the cache, so every

// lookup after the first is a stable map hit and the returned pointer stays

/// valid for the process lifetime.

inline std::map<std::string, std::wstring>& text_cache() noexcept {
    static std::map<std::string, std::wstring> entries;
    return entries;
}

inline const wchar_t* text(const char* key, const wchar_t* fallback) noexcept {
    if (key == nullptr) {
        return fallback == nullptr ? L"" : fallback;
    }
    std::map<std::string, std::wstring>& cache = text_cache();
    const auto found = cache.find(key);
    if (found != cache.end()) {
        return found->second.c_str();
    }
    std::wstring value;
    const std::string& stored = suborno::core::ui_strings::get(key);
    if (!stored.empty()) {
        value = utf8_to_wide(stored);
    }
    if (value.empty() && fallback != nullptr) {
        value.assign(fallback);
    }
    return cache.emplace(key, std::move(value)).first->second.c_str();
}

/// Drops the per-key cache after the locale table changed.

inline void clear_text_cache() noexcept {
    text_cache().clear();
}

// Replaces one {placeholder} in a localized template with a runtime value

// (e.g. the current layout name in the status line). Returns the expanded

/// text; callers hold the result locally (it is not cached).

inline std::wstring format_text(const wchar_t* templ,
                                const wchar_t* placeholder,
                                const wchar_t* value) noexcept {
    if (templ == nullptr) {
        return {};
    }
    std::wstring out;
    out.reserve(wcslen(templ) + (value == nullptr ? 0 : wcslen(value)) + 8);
    const std::wstring needle = placeholder == nullptr ? std::wstring() : placeholder;
    const wchar_t* cursor = templ;
    if (!needle.empty()) {
        while (*cursor != L'\0') {
            const wchar_t* hit = wcsstr(cursor, needle.c_str());
            if (hit == nullptr) {
                break;
            }
            out.append(cursor, hit);
            if (value != nullptr) {
                out.append(value);
            }
            cursor = hit + needle.size();
        }
    }
    out.append(cursor);
    return out;
}

// Loads the locale table for a settings "ui.language" value ("system"

// follows the Windows display language; "en"/"bn" pick a shipped locale).

// Failure keeps whatever strings are active — the shell never renders

/// worse than the compiled English fallbacks.

inline void load_ui_strings(const std::string& language,
                            const std::filesystem::path& i18n_root) noexcept {
    using suborno::core::ui_strings::Locale;
    const bool windows_is_bangla = ::GetUserDefaultUILanguage() == MAKELANGID(0x45, 0x02);
    Locale locale = Locale::english;
    if (language == "bn") {
        locale = Locale::bangla;
    } else if (language == "system") {
        locale = windows_is_bangla ? Locale::bangla : Locale::english;
    }
    std::string error;
    static_cast<void>(suborno::core::ui_strings::load(
        suborno::core::ui_strings::locale_file(i18n_root, locale), error));
}

}  // namespace suborno::platform::windows::app::ui
