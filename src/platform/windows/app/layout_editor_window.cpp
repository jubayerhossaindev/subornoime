#ifndef NOMINMAX
#define NOMINMAX
#endif

#include "suborno/platform/windows/app/layout_editor_window.hpp"

#include <algorithm>
#include <filesystem>
#include <string>
#include <windowsx.h>

#include "suborno/platform/windows/app/ui_theme.hpp"

namespace suborno::platform::windows::app {
namespace {

constexpr wchar_t layout_editor_class[] = L"SubornoLayoutEditorWindow";
constexpr int control_layout = 6101;
constexpr int control_input = 6102;
constexpr int control_rule_key = 6103;
constexpr int control_rule_value = 6104;
constexpr int control_add_rule = 6105;
constexpr int control_apply_layout = 6106;
constexpr int control_close = 6107;
constexpr int control_preview = 6108;

std::string wide_to_utf8(const std::wstring& value) {
    if (value.empty()) {
        return {};
    }
    const int required = ::WideCharToMultiByte(CP_UTF8,
                                                WC_ERR_INVALID_CHARS,
                                                value.data(),
                                                static_cast<int>(value.size()),
                                                nullptr,
                                                0,
                                                nullptr,
                                                nullptr);
    if (required <= 0) {
        return {};
    }
    std::string result(static_cast<std::size_t>(required), '\\0');
    const int converted = ::WideCharToMultiByte(CP_UTF8,
                                                 WC_ERR_INVALID_CHARS,
                                                 value.data(),
                                                 static_cast<int>(value.size()),
                                                 result.data(),
                                                 required,
                                                 nullptr,
                                                 nullptr);
    return converted == required ? result : std::string{};
}

std::wstring read_control_text(HWND control) {
    if (control == nullptr) {
        return {};
    }
    const int length = ::GetWindowTextLengthW(control);
    if (length <= 0) {
        return {};
    }
    std::wstring text(static_cast<std::size_t>(length) + 1U, L'\0');
    const int copied = ::GetWindowTextW(control, text.data(), length + 1);
    text.resize(static_cast<std::size_t>(std::max(0, copied)));
    return text;
}

}  // namespace

LayoutEditorWindow::~LayoutEditorWindow() {
    destroy();
}

int LayoutEditorWindow::scaled(int pixels) const noexcept {
    return ::MulDiv(pixels, static_cast<int>(dpi_), 96);
}

bool LayoutEditorWindow::create(HINSTANCE instance, Host host) {
    if (window_ != nullptr && ::IsWindow(window_) != FALSE) {
        host_ = std::move(host);
        return true;
    }
    instance_ = instance;
    host_ = std::move(host);

    WNDCLASSEXW window_class{};
    window_class.cbSize = sizeof(window_class);
    window_class.style = CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW;
    window_class.lpfnWndProc = &LayoutEditorWindow::window_proc;
    window_class.hInstance = instance_;
    window_class.hCursor = ::LoadCursorW(nullptr, IDC_ARROW);
    window_class.lpszClassName = layout_editor_class;
    if (::RegisterClassExW(&window_class) == 0
        && ::GetLastError() != ERROR_CLASS_ALREADY_EXISTS) {
        return false;
    }

    window_ = ::CreateWindowExW(WS_EX_APPWINDOW,
                                layout_editor_class,
                                L"Suborno Keyboard Layout Editor",
                                WS_POPUP,
                                CW_USEDEFAULT,
                                CW_USEDEFAULT,
                                width_,
                                height_,
                                nullptr,
                                nullptr,
                                instance_,
                                this);
    if (window_ == nullptr) {
        return false;
    }
    dpi_ = ::GetDpiForWindow(window_);
    if (dpi_ == 0) {
        dpi_ = 96;
    }
    width_ = scaled(560);
    height_ = scaled(450);
    rebuild_fonts();
    create_controls();
    layout_controls();

    RECT work_area{};
    ::SystemParametersInfoW(SPI_GETWORKAREA, 0, &work_area, 0);
    const int x = work_area.left + ((work_area.right - work_area.left - width_) / 2);
    const int y = work_area.top + ((work_area.bottom - work_area.top - height_) / 2);
    ::SetWindowPos(window_, nullptr, x, y, width_, height_, SWP_NOZORDER);
    ui::apply_window_treatment(window_, width_, height_, scaled(10));
    return true;
}

void LayoutEditorWindow::create_controls() {
    if (window_ == nullptr) {
        return;
    }
    const DWORD common_style = WS_CHILD | WS_VISIBLE | WS_TABSTOP;
    layout_combo_ = ::CreateWindowExW(0,
                                      WC_COMBOBOXW,
                                      L"",
                                      common_style | CBS_DROPDOWNLIST | WS_VSCROLL,
                                      0, 0, 0, 0,
                                      window_,
                                      reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_layout)),
                                      instance_,
                                      nullptr);
    input_edit_ = ::CreateWindowExW(WS_EX_CLIENTEDGE,
                                    L"EDIT",
                                    L"ami bangla likhchi",
                                    common_style | ES_AUTOHSCROLL,
                                    0, 0, 0, 0,
                                    window_,
                                    reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_input)),
                                    instance_,
                                    nullptr);
    preview_label_ = ::CreateWindowExW(0,
                                       L"STATIC",
                                       L"",
                                       WS_CHILD | WS_VISIBLE | SS_LEFT | SS_NOPREFIX,
                                       0, 0, 0, 0,
                                       window_,
                                       reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_preview)),
                                       instance_,
                                       nullptr);
    rule_key_edit_ = ::CreateWindowExW(WS_EX_CLIENTEDGE,
                                       L"EDIT",
                                       L"",
                                       common_style | ES_AUTOHSCROLL,
                                       0, 0, 0, 0,
                                       window_,
                                       reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_rule_key)),
                                       instance_,
                                       nullptr);
    rule_value_edit_ = ::CreateWindowExW(WS_EX_CLIENTEDGE,
                                         L"EDIT",
                                         L"",
                                         common_style | ES_AUTOHSCROLL,
                                         0, 0, 0, 0,
                                         window_,
                                         reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_rule_value)),
                                         instance_,
                                         nullptr);
    add_rule_button_ = ::CreateWindowExW(0, L"BUTTON", L"Add Rule",
                                          common_style | BS_PUSHBUTTON,
                                          0, 0, 0, 0, window_,
                                          reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_add_rule)),
                                          instance_, nullptr);
    apply_layout_button_ = ::CreateWindowExW(0, L"BUTTON", L"Set Active Layout",
                                              common_style | BS_PUSHBUTTON,
                                              0, 0, 0, 0, window_,
                                              reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_apply_layout)),
                                              instance_, nullptr);
    close_button_ = ::CreateWindowExW(0, L"BUTTON", L"Close",
                                      common_style | BS_PUSHBUTTON,
                                      0, 0, 0, 0, window_,
                                      reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_close)),
                                      instance_, nullptr);

    const std::vector<HWND> controls{
        layout_combo_, input_edit_, rule_key_edit_, rule_value_edit_,
        add_rule_button_, apply_layout_button_, close_button_};
    for (HWND control : controls) {
        if (control == nullptr) {
            continue;
        }
        ::SendMessageW(control,
                       WM_SETFONT,
                       reinterpret_cast<WPARAM>(message_font_),
                       TRUE);
    }
    if (rule_value_edit_ != nullptr) {
        ::SendMessageW(rule_value_edit_,
                       WM_SETFONT,
                       reinterpret_cast<WPARAM>(bangla_font_),
                       TRUE);
    }

    layouts_.clear();
    if (host_.layouts) {
        layouts_ = host_.layouts();
    }
    if (layout_combo_ != nullptr) {
        for (const auto& [id, name] : layouts_) {
            (void)id;
            ::SendMessageW(layout_combo_, CB_ADDSTRING, 0, reinterpret_cast<LPARAM>(name.c_str()));
        }
        const std::string active = host_.active_layout_id ? host_.active_layout_id() : std::string{};
        const auto iterator = std::find_if(layouts_.begin(), layouts_.end(),
                                           [&active](const auto& item) { return item.first == active; });
        selected_layout_index_ = iterator == layouts_.end()
                                     ? 0
                                     : static_cast<int>(iterator - layouts_.begin());
        if (!layouts_.empty()) {
            ::SendMessageW(layout_combo_, CB_SETCURSEL,
                           static_cast<WPARAM>(selected_layout_index_), 0);
        }
    }
    if (edit_brush_ != nullptr) {
        ::DeleteObject(edit_brush_);
    }
    edit_brush_ = ::CreateSolidBrush(ui::theme_surface_raised());
    update_preview();
}

void LayoutEditorWindow::layout_controls() {
    if (window_ == nullptr) {
        return;
    }
    const int margin = scaled(24);
    const int content_width = width_ - margin * 2;
    const int edit_height = scaled(32);
    const auto place = [](HWND control, int x, int y, int width, int height) {
        if (control != nullptr) {
            ::SetWindowPos(control, nullptr, x, y, width, height, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    };
    place(layout_combo_, margin, scaled(62), content_width, edit_height);
    place(input_edit_, margin, scaled(126), content_width, edit_height);
    place(preview_label_, margin + scaled(14), scaled(198),
          content_width - scaled(28), scaled(34));
    place(rule_key_edit_, margin, scaled(298), scaled(174), edit_height);
    place(rule_value_edit_, margin + scaled(184), scaled(298), scaled(190), edit_height);
    place(add_rule_button_, margin + scaled(382), scaled(298), content_width - scaled(382), edit_height);
    place(apply_layout_button_, width_ - scaled(184), height_ - scaled(48), scaled(160), scaled(32));
    place(close_button_, width_ - scaled(84), scaled(8), scaled(60), scaled(28));
}

void LayoutEditorWindow::rebuild_fonts() {
    if (message_font_ != nullptr) {
        ::DeleteObject(message_font_);
    }
    if (heading_font_ != nullptr) {
        ::DeleteObject(heading_font_);
    }
    if (bangla_font_ != nullptr) {
        ::DeleteObject(bangla_font_);
    }
    message_font_ = ui::create_message_font();
    heading_font_ = ui::create_heading_font(dpi_);
    const std::wstring& family = ui::ui_font_family();
    if (!family.empty() && family.size() < LF_FACESIZE) {
        bangla_font_ = ::CreateFontW(-scaled(16), 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE,
                                     DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
                                     CLEARTYPE_QUALITY, DEFAULT_PITCH | FF_DONTCARE, family.c_str());
    }
    if (bangla_font_ == nullptr) {
        bangla_font_ = ::CreateFontW(-scaled(16), 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE,
                                     DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
                                     CLEARTYPE_QUALITY, DEFAULT_PITCH | FF_DONTCARE, L"Nirmala UI");
    }
}

void LayoutEditorWindow::update_preview() {
    if (input_edit_ == nullptr) {
        return;
    }
    const std::wstring input = read_control_text(input_edit_);
    const std::string utf8_input = wide_to_utf8(input);
    std::string layout_id;
    if (layout_combo_ != nullptr && selected_layout_index_ >= 0
        && selected_layout_index_ < static_cast<int>(layouts_.size())) {
        layout_id = layouts_[static_cast<std::size_t>(selected_layout_index_)].first;
    }
    preview_text_ = host_.preview && !layout_id.empty()
                        ? host_.preview(layout_id, utf8_input)
                        : std::wstring{};
    if (preview_text_.empty() && !input.empty()) {
        preview_text_ = input;
    }
    if (preview_label_ != nullptr) {
        ::SetWindowTextW(preview_label_, preview_text_.c_str());
    }
    ::InvalidateRect(window_, nullptr, FALSE);
}

void LayoutEditorWindow::add_rule() {
    const std::string key = wide_to_utf8(read_control_text(rule_key_edit_));
    const std::string value = wide_to_utf8(read_control_text(rule_value_edit_));
    if (key.empty() || value.empty()) {
        status_text_ = L"Enter both a Roman key and a Bangla replacement.";
        ::InvalidateRect(window_, nullptr, FALSE);
        return;
    }
    std::wstring error;
    if (!host_.add_autocorrect_rule || !host_.add_autocorrect_rule(key, value, error)) {
        status_text_ = error.empty() ? L"The custom rule could not be saved." : std::move(error);
        ::InvalidateRect(window_, nullptr, FALSE);
        return;
    }
    ::SetWindowTextW(rule_key_edit_, L"");
    ::SetWindowTextW(rule_value_edit_, L"");
    status_text_ = L"Custom autocorrect rule saved.";
    update_preview();
}

void LayoutEditorWindow::paint(HDC device_context) {
    RECT client{};
    ::GetClientRect(window_, &client);
    ui::fill_rounded(device_context, client, ui::theme_surface(), scaled(ui::metrics::radius_large));
    ui::draw_text(device_context, L"Keyboard Layout Editor & Live Tester",
                  RECT{scaled(24), scaled(8), width_ - scaled(100), scaled(38)},
                  ui::theme_text(), DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    ui::draw_text(device_context, L"Choose a layout",
                  RECT{scaled(24), scaled(38), width_ - scaled(24), scaled(60)},
                  ui::theme_text_inactive(), DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    ui::draw_text(device_context, L"Type ASCII test keys below to verify live output",
                  RECT{scaled(24), scaled(98), width_ - scaled(24), scaled(120)},
                  ui::theme_text_inactive(), DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    RECT preview_card{scaled(24), scaled(170), width_ - scaled(24), scaled(238)};
    ui::fill_rounded(device_context, preview_card, ui::theme_surface_card(), scaled(8));
    ui::draw_text(device_context, L"Live preview",
                  RECT{scaled(38), scaled(174), width_ - scaled(38), scaled(198)},
                  ui::theme_text_inactive(), DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    ui::draw_text(device_context,
                  L"Custom Auto-Correct Rule  (Roman Trigger  →  Bangla Replacement)",
                  RECT{scaled(24), scaled(260), width_ - scaled(24), scaled(288)},
                  ui::theme_text(),
                  DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
    if (!status_text_.empty()) {
        ui::draw_text(device_context, status_text_.c_str(),
                      RECT{scaled(24), scaled(344), width_ - scaled(24), scaled(380)},
                      ui::theme_information(), DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

void LayoutEditorWindow::show() {
    if (window_ == nullptr) {
        return;
    }
    if (layout_combo_ != nullptr && host_.active_layout_id) {
        const std::string active = host_.active_layout_id();
        const auto iterator = std::find_if(layouts_.begin(), layouts_.end(),
                                           [&active](const auto& item) { return item.first == active; });
        if (iterator != layouts_.end()) {
            selected_layout_index_ = static_cast<int>(iterator - layouts_.begin());
            ::SendMessageW(layout_combo_, CB_SETCURSEL, static_cast<WPARAM>(selected_layout_index_), 0);
        }
    }
    update_preview();
    ::ShowWindow(window_, SW_SHOWNORMAL);
    ::SetForegroundWindow(window_);
    ::SetFocus(input_edit_);
}

void LayoutEditorWindow::hide() {
    if (window_ != nullptr) {
        ::ShowWindow(window_, SW_HIDE);
    }
}

bool LayoutEditorWindow::visible() const noexcept {
    return window_ != nullptr && ::IsWindowVisible(window_) != FALSE;
}

void LayoutEditorWindow::refresh_theme() {
    if (edit_brush_ != nullptr) {
        ::DeleteObject(edit_brush_);
    }
    edit_brush_ = ::CreateSolidBrush(ui::theme_surface_raised());
    ::InvalidateRect(window_, nullptr, TRUE);
}

void LayoutEditorWindow::destroy() {
    if (window_ != nullptr) {
        ::DestroyWindow(window_);
        window_ = nullptr;
    }
    if (edit_brush_ != nullptr) {
        ::DeleteObject(edit_brush_);
        edit_brush_ = nullptr;
    }
    for (HFONT* font : {&message_font_, &heading_font_, &bangla_font_}) {
        if (*font != nullptr) {
            ::DeleteObject(*font);
            *font = nullptr;
        }
    }
}

LRESULT CALLBACK LayoutEditorWindow::window_proc(HWND window,
                                                 UINT message,
                                                 WPARAM w_param,
                                                 LPARAM l_param) {
    auto* self = reinterpret_cast<LayoutEditorWindow*>(
        ::GetWindowLongPtrW(window, GWLP_USERDATA));
    if (message == WM_NCCREATE) {
        const auto* create = reinterpret_cast<const CREATESTRUCTW*>(l_param);
        self = static_cast<LayoutEditorWindow*>(create->lpCreateParams);
        self->window_ = window;
        ::SetWindowLongPtrW(window, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(self));
    }
    if (self == nullptr) {
        return ::DefWindowProcW(window, message, w_param, l_param);
    }
    return self->handle_message(message, w_param, l_param);
}

LRESULT LayoutEditorWindow::handle_message(UINT message, WPARAM w_param, LPARAM l_param) {
    switch (message) {
    case WM_ERASEBKGND:
        return TRUE;
    case WM_PAINT: {
        PAINTSTRUCT paint_state{};
        HDC device_context = ::BeginPaint(window_, &paint_state);
        paint(device_context);
        ::EndPaint(window_, &paint_state);
        return 0;
    }
    case WM_CTLCOLOREDIT:
    case WM_CTLCOLORLISTBOX:
    case WM_CTLCOLORSTATIC: {
        HDC device_context = reinterpret_cast<HDC>(w_param);
        ::SetTextColor(device_context, ui::theme_text());
        ::SetBkColor(device_context, ui::theme_surface_raised());
        return reinterpret_cast<LRESULT>(edit_brush_);
    }
    case WM_CTLCOLORBTN: {
        HDC device_context = reinterpret_cast<HDC>(w_param);
        ::SetTextColor(device_context, ui::theme_text());
        ::SetBkColor(device_context, ui::theme_surface_raised());
        return reinterpret_cast<LRESULT>(edit_brush_);
    }
    case WM_COMMAND: {
        const int control_id = LOWORD(w_param);
        const int notification = HIWORD(w_param);
        if (control_id == control_input && notification == EN_CHANGE) {
            update_preview();
            return 0;
        }
        if (control_id == control_layout && notification == CBN_SELCHANGE) {
            selected_layout_index_ = static_cast<int>(
                ::SendMessageW(layout_combo_, CB_GETCURSEL, 0, 0));
            update_preview();
            return 0;
        }
        if (control_id == control_add_rule && notification == BN_CLICKED) {
            add_rule();
            return 0;
        }
        if (control_id == control_apply_layout && notification == BN_CLICKED) {
            if (selected_layout_index_ >= 0
                && selected_layout_index_ < static_cast<int>(layouts_.size())
                && host_.select_layout) {
                host_.select_layout(layouts_[static_cast<std::size_t>(selected_layout_index_)].first);
                status_text_ = L"Active keyboard layout updated.";
                ::InvalidateRect(window_, nullptr, FALSE);
            }
            return 0;
        }
        if (control_id == control_close && notification == BN_CLICKED) {
            hide();
            return 0;
        }
        break;
    }
    case WM_LBUTTONDOWN: {
        const int x = GET_X_LPARAM(l_param);
        const int y = GET_Y_LPARAM(l_param);
        if (y <= scaled(42) && x < width_ - scaled(90)) {
            dragging_ = true;
            ::GetCursorPos(&drag_cursor_);
            RECT rect{};
            ::GetWindowRect(window_, &rect);
            drag_window_ = POINT{rect.left, rect.top};
            ::SetCapture(window_);
        }
        return 0;
    }
    case WM_MOUSEMOVE:
        if (dragging_) {
            POINT cursor{};
            ::GetCursorPos(&cursor);
            ::SetWindowPos(window_, nullptr,
                           drag_window_.x + cursor.x - drag_cursor_.x,
                           drag_window_.y + cursor.y - drag_cursor_.y,
                           0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            return 0;
        }
        break;
    case WM_LBUTTONUP:
        if (dragging_) {
            ::ReleaseCapture();
            dragging_ = false;
        }
        return 0;
    case WM_DPICHANGED: {
        dpi_ = HIWORD(w_param);
        if (dpi_ == 0) {
            dpi_ = 96;
        }
        width_ = scaled(560);
        height_ = scaled(450);
        rebuild_fonts();
        layout_controls();
        const auto* suggested = reinterpret_cast<const RECT*>(l_param);
        if (suggested != nullptr) {
            ::SetWindowPos(window_, nullptr, suggested->left, suggested->top,
                           suggested->right - suggested->left,
                           suggested->bottom - suggested->top,
                           SWP_NOZORDER | SWP_NOACTIVATE);
        }
        ::InvalidateRect(window_, nullptr, TRUE);
        return 0;
    }
    case WM_THEMECHANGED:
        refresh_theme();
        return 0;
    case WM_KEYDOWN:
        if (w_param == VK_ESCAPE) {
            hide();
            return 0;
        }
        break;
    case WM_CLOSE:
        hide();
        return 0;
    default:
        break;
    }
    return ::DefWindowProcW(window_, message, w_param, l_param);
}

}  // namespace suborno::platform::windows::app
