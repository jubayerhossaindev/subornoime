#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <winsock2.h>
#include <ws2tcpip.h>

#include "suborno/platform/windows/app/sync_type_window.hpp"

#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>
#include <windowsx.h>

#include "suborno/platform/windows/app/ui_theme.hpp"

namespace suborno::platform::windows::app {
namespace {
constexpr wchar_t sync_type_class[] = L"SubornoSyncTypeWindow";
constexpr int qr_size = 25;
constexpr int control_local_ip = 6201;
constexpr int control_copy_ip = 6202;

// ISO/IEC 18004 QR Code Version 2-L (25x25), byte mode, mask 0.
class QrVersion2Encoder final {
  public:
    static std::array<std::uint8_t, qr_size * qr_size> encode(const std::string& payload) {
        std::vector<std::uint8_t> bits;
        const auto push_bits = [&bits](std::uint32_t value, int count) {
            for (int bit = count - 1; bit >= 0; --bit) {
                bits.push_back(static_cast<std::uint8_t>((value >> bit) & 1U));
            }
        };
        const std::size_t length = std::min<std::size_t>(payload.size(), 32);
        push_bits(0x4U, 4);
        push_bits(static_cast<std::uint32_t>(length), 8);
        for (std::size_t index = 0; index < length; ++index) {
            push_bits(static_cast<std::uint8_t>(payload[index]), 8);
        }
        const std::size_t data_bits = 34U * 8U;
        push_bits(0, static_cast<int>(std::min<std::size_t>(4, data_bits - bits.size())));
        while ((bits.size() % 8U) != 0U) {
            bits.push_back(0);
        }

        std::vector<std::uint8_t> codewords(34, 0);
        for (std::size_t index = 0; index < bits.size() / 8U; ++index) {
            std::uint8_t byte = 0;
            for (int bit = 0; bit < 8; ++bit) {
                byte = static_cast<std::uint8_t>(
                    (byte << 1U) | bits[index * 8U + static_cast<std::size_t>(bit)]);
            }
            codewords[index] = byte;
        }
        constexpr std::uint8_t padding[2]{0xEC, 0x11};
        for (std::size_t index = bits.size() / 8U, pad = 0; index < 34; ++index, ++pad) {
            codewords[index] = padding[pad & 1U];
        }

        constexpr std::uint8_t generator[11]{1, 216, 194, 159, 111, 199, 94, 95, 113, 157, 193};
        std::array<std::uint8_t, 10> ecc{};
        const auto multiply = [](std::uint8_t left, std::uint8_t right) {
            std::uint8_t result = 0;
            for (int bit = 0; bit < 8; ++bit) {
                if ((right & 1U) != 0U) {
                    result ^= left;
                }
                const bool high = (left & 0x80U) != 0U;
                left = static_cast<std::uint8_t>(left << 1U);
                if (high) {
                    left ^= 0x1DU;
                }
                right = static_cast<std::uint8_t>(right >> 1U);
            }
            return result;
        };
        for (const std::uint8_t value : codewords) {
            const std::uint8_t factor = static_cast<std::uint8_t>(value ^ ecc[0]);
            for (int index = 0; index < 9; ++index) {
                ecc[static_cast<std::size_t>(index)] = ecc[static_cast<std::size_t>(index + 1)];
            }
            ecc[9] = 0;
            for (int index = 0; index < 10; ++index) {
                ecc[static_cast<std::size_t>(index)] ^= multiply(generator[index + 1], factor);
            }
        }
        codewords.insert(codewords.end(), ecc.begin(), ecc.end());

        std::array<std::uint8_t, qr_size * qr_size> modules{};
        std::array<std::uint8_t, qr_size * qr_size> function{};
        const auto set_function = [&modules, &function](int x, int y, bool dark) {
            if (x >= 0 && x < qr_size && y >= 0 && y < qr_size) {
                const std::size_t index = static_cast<std::size_t>(y * qr_size + x);
                modules[index] = dark ? 1U : 0U;
                function[index] = 1U;
            }
        };
        const auto finder = [&set_function](int ox, int oy) {
            for (int dy = -1; dy <= 7; ++dy) {
                for (int dx = -1; dx <= 7; ++dx) {
                    const bool separator = dx == -1 || dx == 7 || dy == -1 || dy == 7;
                    const bool border = dx == 0 || dx == 6 || dy == 0 || dy == 6;
                    const bool center = dx >= 2 && dx <= 4 && dy >= 2 && dy <= 4;
                    set_function(ox + dx, oy + dy, !separator && (border || center));
                }
            }
        };
        finder(0, 0);
        finder(qr_size - 7, 0);
        finder(0, qr_size - 7);
        for (int dy = -2; dy <= 2; ++dy) {
            for (int dx = -2; dx <= 2; ++dx) {
                set_function(18 + dx, 18 + dy, std::max(std::abs(dx), std::abs(dy)) != 1);
            }
        }
        for (int index = 8; index < qr_size - 8; ++index) {
            set_function(index, 6, (index % 2) == 0);
            set_function(6, index, (index % 2) == 0);
        }
        set_function(8, qr_size - 8, true);

        const auto format = [&set_function](std::uint16_t value) {
            for (int index = 0; index <= 5; ++index) {
                set_function(8, index, ((value >> index) & 1U) != 0U);
            }
            set_function(8, 7, ((value >> 6) & 1U) != 0U);
            set_function(8, 8, ((value >> 7) & 1U) != 0U);
            set_function(7, 8, ((value >> 8) & 1U) != 0U);
            for (int index = 9; index < 15; ++index) {
                set_function(14 - index, 8, ((value >> index) & 1U) != 0U);
            }
            for (int index = 0; index <= 7; ++index) {
                set_function(qr_size - 1 - index, 8, ((value >> index) & 1U) != 0U);
            }
            for (int index = 8; index < 15; ++index) {
                set_function(8, qr_size - 15 + index, ((value >> index) & 1U) != 0U);
            }
        };
        format(0x77C4U);

        std::size_t bit_index = 0;
        for (int right = qr_size - 1; right >= 1; right -= 2) {
            if (right == 6) {
                right = 5;
            }
            for (int vertical = 0; vertical < qr_size; ++vertical) {
                for (int offset = 0; offset < 2; ++offset) {
                    const int x = right - offset;
                    const bool upward = (((right + 1) & 2) == 0);
                    const int y = upward ? (qr_size - 1 - vertical) : vertical;
                    const std::size_t index = static_cast<std::size_t>(y * qr_size + x);
                    if (function[index] != 0U) {
                        continue;
                    }
                    bool value = false;
                    if (bit_index < codewords.size() * 8U) {
                        value = ((codewords[bit_index / 8U] >> (7U - (bit_index % 8U))) & 1U) != 0U;
                        ++bit_index;
                    }
                    if (((x + y) % 2) == 0) {
                        value = !value;
                    }
                    modules[index] = value ? 1U : 0U;
                }
            }
        }
        return modules;
    }
};

std::wstring detect_local_ipv4() {
    WSADATA winsock{};
    if (::WSAStartup(MAKEWORD(2, 2), &winsock) != 0) {
        return L"127.0.0.1";
    }
    std::wstring result = L"127.0.0.1";
    char host[256]{};
    if (::gethostname(host, static_cast<int>(sizeof(host))) == 0) {
        addrinfo hints{};
        hints.ai_family = AF_INET;
        hints.ai_socktype = SOCK_STREAM;
        addrinfo* list = nullptr;
        if (::getaddrinfo(host, nullptr, &hints, &list) == 0 && list != nullptr) {
            for (addrinfo* entry = list; entry != nullptr; entry = entry->ai_next) {
                if (entry->ai_addr == nullptr) {
                    continue;
                }
                const auto* address = reinterpret_cast<const sockaddr_in*>(entry->ai_addr);
                char buffer[INET_ADDRSTRLEN]{};
                if (::inet_ntop(AF_INET, &address->sin_addr, buffer, sizeof(buffer)) == nullptr) {
                    continue;
                }
                const std::string ipv4(buffer);
                if (ipv4 == "127.0.0.1" || ipv4.rfind("169.254.", 0) == 0) {
                    continue;
                }
                const int needed = ::MultiByteToWideChar(CP_UTF8, 0, ipv4.data(),
                                                         static_cast<int>(ipv4.size()), nullptr, 0);
                if (needed > 0) {
                    result.assign(static_cast<std::size_t>(needed), L'\0');
                    ::MultiByteToWideChar(CP_UTF8, 0, ipv4.data(), static_cast<int>(ipv4.size()),
                                          result.data(), needed);
                }
                break;
            }
            ::freeaddrinfo(list);
        }
    }
    ::WSACleanup();
    return result;
}

std::string utf8_ip(const std::wstring& address) {
    if (address.empty()) {
        return {};
    }
    const int needed = ::WideCharToMultiByte(CP_UTF8, 0, address.data(),
                                              static_cast<int>(address.size()), nullptr, 0,
                                              nullptr, nullptr);
    if (needed <= 0) {
        return {};
    }
    std::string result(static_cast<std::size_t>(needed), '\0');
    const int written = ::WideCharToMultiByte(CP_UTF8, 0, address.data(),
                                               static_cast<int>(address.size()), result.data(),
                                               needed, nullptr, nullptr);
    return written == needed ? result : std::string{};
}
}  // namespace

SyncTypeWindow::~SyncTypeWindow() {
    destroy();
}

int SyncTypeWindow::scaled(int pixels) const noexcept {
    return ::MulDiv(pixels, static_cast<int>(dpi_), 96);
}

bool SyncTypeWindow::create(HINSTANCE instance) {
    if (window_ != nullptr && ::IsWindow(window_) != FALSE) {
        return true;
    }
    instance_ = instance;
    WNDCLASSEXW window_class{};
    window_class.cbSize = sizeof(window_class);
    window_class.style = CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW;
    window_class.lpfnWndProc = &SyncTypeWindow::window_proc;
    window_class.hInstance = instance_;
    window_class.hCursor = ::LoadCursorW(nullptr, IDC_ARROW);
    window_class.lpszClassName = sync_type_class;
    if (::RegisterClassExW(&window_class) == 0
        && ::GetLastError() != ERROR_CLASS_ALREADY_EXISTS) {
        return false;
    }
    window_ = ::CreateWindowExW(WS_EX_APPWINDOW, sync_type_class,
                                L"Suborno SyncType — Local Pairing", WS_POPUP,
                                CW_USEDEFAULT, CW_USEDEFAULT, width_, height_,
                                nullptr, nullptr, instance_, this);
    if (window_ == nullptr) {
        return false;
    }
    dpi_ = ::GetDpiForWindow(window_);
    if (dpi_ == 0) {
        dpi_ = 96;
    }
    width_ = scaled(360);
    height_ = scaled(410);
    rebuild_fonts();
    close_rect_ = RECT{width_ - scaled(38), scaled(4), width_ - scaled(6), scaled(36)};
    copy_rect_ = RECT{width_ / 2 - scaled(64), height_ - scaled(48),
                      width_ / 2 + scaled(64), height_ - scaled(16)};
    address_label_ = ::CreateWindowExW(
        0, L"STATIC", local_ip_.c_str(),
        WS_CHILD | WS_VISIBLE | SS_CENTER | SS_CENTERIMAGE | SS_NOPREFIX,
        scaled(20), scaled(94), width_ - scaled(40), scaled(32),
        window_, reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_local_ip)),
        instance_, nullptr);
    copy_button_ = ::CreateWindowExW(
        0, L"BUTTON", L"Copy IP",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
        copy_rect_.left, copy_rect_.top,
        copy_rect_.right - copy_rect_.left, copy_rect_.bottom - copy_rect_.top,
        window_, reinterpret_cast<HMENU>(static_cast<INT_PTR>(control_copy_ip)),
        instance_, nullptr);
    if (address_label_ == nullptr || copy_button_ == nullptr) {
        destroy();
        return false;
    }
    RECT work_area{};
    ::SystemParametersInfoW(SPI_GETWORKAREA, 0, &work_area, 0);
    const int x = work_area.left + ((work_area.right - work_area.left - width_) / 2);
    const int y = work_area.top + ((work_area.bottom - work_area.top - height_) / 2);
    ::SetWindowPos(window_, nullptr, x, y, width_, height_, SWP_NOZORDER);
    ui::apply_window_treatment(window_, width_, height_, scaled(10));
    if (message_font_ != nullptr) {
        ::SendMessageW(address_label_, WM_SETFONT,
                       reinterpret_cast<WPARAM>(message_font_), TRUE);
        ::SendMessageW(copy_button_, WM_SETFONT,
                       reinterpret_cast<WPARAM>(message_font_), TRUE);
    }
    refresh_network_info();
    return true;
}

void SyncTypeWindow::rebuild_fonts() {
    if (heading_font_ != nullptr) {
        ::DeleteObject(heading_font_);
    }
    if (message_font_ != nullptr) {
        ::DeleteObject(message_font_);
    }
    if (address_font_ != nullptr) {
        ::DeleteObject(address_font_);
    }
    heading_font_ = ui::create_heading_font(dpi_);
    message_font_ = ui::create_message_font();
    address_font_ = ::CreateFontW(-scaled(18), 0, 0, 0, FW_SEMIBOLD, FALSE, FALSE, FALSE,
                                  DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
                                  CLEARTYPE_QUALITY, DEFAULT_PITCH | FF_DONTCARE, L"Segoe UI");
}

void SyncTypeWindow::refresh_network_info() {
    local_ip_ = detect_local_ipv4();
    status_text_.clear();
    if (address_label_ != nullptr) {
        ::SetWindowTextW(address_label_, local_ip_.c_str());
    }
}

void SyncTypeWindow::copy_address() {
    if (window_ == nullptr || !::OpenClipboard(window_)) {
        status_text_ = L"Windows clipboard is currently unavailable.";
        ::InvalidateRect(window_, nullptr, FALSE);
        return;
    }
    ::EmptyClipboard();
    const std::size_t bytes = (local_ip_.size() + 1U) * sizeof(wchar_t);
    HGLOBAL memory = ::GlobalAlloc(GMEM_MOVEABLE, bytes);
    if (memory == nullptr) {
        ::CloseClipboard();
        status_text_ = L"Could not allocate clipboard storage.";
        ::InvalidateRect(window_, nullptr, FALSE);
        return;
    }
    void* destination = ::GlobalLock(memory);
    if (destination == nullptr) {
        ::GlobalFree(memory);
        ::CloseClipboard();
        status_text_ = L"Could not lock clipboard storage.";
        ::InvalidateRect(window_, nullptr, FALSE);
        return;
    }
    std::memcpy(destination, local_ip_.c_str(), bytes);
    ::GlobalUnlock(memory);
    if (::SetClipboardData(CF_UNICODETEXT, memory) == nullptr) {
        ::GlobalFree(memory);
        status_text_ = L"Windows rejected the clipboard text.";
    } else {
        status_text_ = L"Local IP address copied.";
    }
    ::CloseClipboard();
    ::InvalidateRect(window_, nullptr, FALSE);
}

void SyncTypeWindow::show() {
    if (window_ == nullptr) {
        return;
    }
    refresh_network_info();
    ::ShowWindow(window_, SW_SHOWNORMAL);
    ::SetForegroundWindow(window_);
    ::InvalidateRect(window_, nullptr, TRUE);
}

void SyncTypeWindow::hide() {
    if (window_ != nullptr) {
        ::ShowWindow(window_, SW_HIDE);
    }
}

bool SyncTypeWindow::visible() const noexcept {
    return window_ != nullptr && ::IsWindowVisible(window_) != FALSE;
}

void SyncTypeWindow::refresh_theme() {
    if (window_ != nullptr) {
        ::InvalidateRect(window_, nullptr, TRUE);
    }
}

void SyncTypeWindow::destroy() {
    if (window_ != nullptr) {
        ::DestroyWindow(window_);
        window_ = nullptr;
    }
    for (HFONT* font : {&heading_font_, &message_font_, &address_font_}) {
        if (*font != nullptr) {
            ::DeleteObject(*font);
            *font = nullptr;
        }
    }
}

void SyncTypeWindow::paint(HDC device_context) {
    RECT client{};
    ::GetClientRect(window_, &client);
    ui::fill_rounded(device_context, client, ui::theme_surface(), scaled(ui::metrics::radius_large));
    if (heading_font_ != nullptr) {
        ::SelectObject(device_context, heading_font_);
    }
    ui::draw_text(device_context, L"Suborno SyncType",
                  RECT{scaled(20), scaled(6), width_ - scaled(48), scaled(34)},
                  ui::theme_text(), DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    if (message_font_ != nullptr) {
        ::SelectObject(device_context, message_font_);
    }
    ui::draw_text(device_context,
                  L"Open SyncType on the other device and scan this QR or enter the IP:",
                  RECT{scaled(20), scaled(48), width_ - scaled(20), scaled(92)},
                  ui::theme_text(), DT_CENTER | DT_WORDBREAK);

    const int qr_box_size = scaled(203);
    const int qr_x = (width_ - qr_box_size) / 2;
    const int qr_y = scaled(136);
    RECT qr_background{qr_x, qr_y, qr_x + qr_box_size, qr_y + qr_box_size};
    ui::fill_rounded(device_context, qr_background, RGB(255, 255, 255), scaled(3));
    const auto modules = QrVersion2Encoder::encode("suborno://" + utf8_ip(local_ip_));
    const int units = qr_size + 4;
    const int cell = std::max(1, qr_box_size / units);
    const int offset_x = qr_x + (qr_box_size - units * cell) / 2;
    const int offset_y = qr_y + (qr_box_size - units * cell) / 2;
    HBRUSH black = ::CreateSolidBrush(RGB(0, 0, 0));
    if (black != nullptr) {
        for (int y = 0; y < qr_size; ++y) {
            for (int x = 0; x < qr_size; ++x) {
                if (modules[static_cast<std::size_t>(y * qr_size + x)] == 0U) {
                    continue;
                }
                RECT module{offset_x + (x + 2) * cell,
                            offset_y + (y + 2) * cell,
                            offset_x + (x + 3) * cell,
                            offset_y + (y + 3) * cell};
                ::FillRect(device_context, &module, black);
            }
        }
        ::DeleteObject(black);
    }
    if (message_font_ != nullptr) {
        ::SelectObject(device_context, message_font_);
    }
    ui::draw_text(device_context,
                  L"Local address preview only — pairing transport is not enabled in this build.",
                  RECT{scaled(18), height_ - scaled(82), width_ - scaled(18), height_ - scaled(54)},
                  ui::theme_text_inactive(), DT_CENTER | DT_WORDBREAK | DT_END_ELLIPSIS);
    if (!status_text_.empty()) {
        ui::draw_text(device_context, status_text_.c_str(),
                      RECT{scaled(18), height_ - scaled(54), width_ - scaled(18), height_ - scaled(36)},
                      ui::theme_information(), DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    const int center_x = (close_rect_.left + close_rect_.right) / 2;
    const int center_y = (close_rect_.top + close_rect_.bottom) / 2;
    HPEN pen = ui::create_round_pen(scaled(2), ui::theme_text());
    if (pen != nullptr) {
        const HGDIOBJ previous = ::SelectObject(device_context, pen);
        const int arm = scaled(5);
        ::MoveToEx(device_context, center_x - arm, center_y - arm, nullptr);
        ::LineTo(device_context, center_x + arm, center_y + arm);
        ::MoveToEx(device_context, center_x + arm, center_y - arm, nullptr);
        ::LineTo(device_context, center_x - arm, center_y + arm);
        ::SelectObject(device_context, previous);
        ::DeleteObject(pen);
    }
}

LRESULT CALLBACK SyncTypeWindow::window_proc(HWND window, UINT message, WPARAM w_param, LPARAM l_param) {
    auto* self = reinterpret_cast<SyncTypeWindow*>(::GetWindowLongPtrW(window, GWLP_USERDATA));
    if (message == WM_NCCREATE) {
        const auto* create = reinterpret_cast<const CREATESTRUCTW*>(l_param);
        self = static_cast<SyncTypeWindow*>(create->lpCreateParams);
        self->window_ = window;
        ::SetWindowLongPtrW(window, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(self));
    }
    if (self == nullptr) {
        return ::DefWindowProcW(window, message, w_param, l_param);
    }
    return self->handle_message(message, w_param, l_param);
}

LRESULT SyncTypeWindow::handle_message(UINT message, WPARAM w_param, LPARAM l_param) {
    switch (message) {
    case WM_ERASEBKGND:
        return TRUE;
    case WM_DRAWITEM: {
        const auto* item = reinterpret_cast<const DRAWITEMSTRUCT*>(l_param);
        if (item != nullptr && item->CtlID == control_copy_ip) {
            const RECT bounds = item->rcItem;
            ui::fill_rounded(item->hDC, bounds,
                             (item->itemState & ODS_SELECTED) != 0
                                 ? ui::theme_surface_pressed()
                                 : ui::theme_surface_raised(),
                             scaled(ui::metrics::radius_medium));
            ui::frame_rounded(item->hDC, bounds, ui::theme_control_border(),
                              scaled(ui::metrics::radius_medium));
            ui::draw_text(item->hDC, L"Copy IP", bounds, ui::theme_text(),
                          DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            return TRUE;
        }
        break;
    }
    case WM_CTLCOLORSTATIC: {
        HDC context = reinterpret_cast<HDC>(w_param);
        ::SetTextColor(context, ui::theme_text());
        ::SetBkMode(context, TRANSPARENT);
        return reinterpret_cast<LRESULT>(::GetStockObject(NULL_BRUSH));
    }
    case WM_COMMAND:
        if (LOWORD(w_param) == control_copy_ip && HIWORD(w_param) == BN_CLICKED) {
            copy_address();
            return 0;
        }
        break;
    case WM_PAINT: {
        PAINTSTRUCT paint_state{};
        HDC device_context = ::BeginPaint(window_, &paint_state);
        paint(device_context);
        ::EndPaint(window_, &paint_state);
        return 0;
    }
    case WM_MOUSEMOVE: {
        const POINT point{GET_X_LPARAM(l_param), GET_Y_LPARAM(l_param)};
        const bool hover = ::PtInRect(&copy_rect_, point) != FALSE;
        if (hover != copy_hover_) {
            copy_hover_ = hover;
            ::InvalidateRect(window_, &copy_rect_, FALSE);
        }
        if (dragging_) {
            POINT cursor{};
            ::GetCursorPos(&cursor);
            ::SetWindowPos(window_, nullptr,
                           drag_window_.x + cursor.x - drag_cursor_.x,
                           drag_window_.y + cursor.y - drag_cursor_.y,
                           0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        TRACKMOUSEEVENT tracking{sizeof(tracking), TME_LEAVE, window_, 0};
        ::TrackMouseEvent(&tracking);
        return 0;
    }
    case WM_MOUSELEAVE:
        if (copy_hover_) {
            copy_hover_ = false;
            ::InvalidateRect(window_, &copy_rect_, FALSE);
        }
        return 0;
    case WM_LBUTTONDOWN: {
        const POINT point{GET_X_LPARAM(l_param), GET_Y_LPARAM(l_param)};
        if (::PtInRect(&close_rect_, point) != FALSE) {
            hide();
        } else if (point.y <= scaled(40)) {
            dragging_ = true;
            ::GetCursorPos(&drag_cursor_);
            RECT rectangle{};
            ::GetWindowRect(window_, &rectangle);
            drag_window_ = POINT{rectangle.left, rectangle.top};
            ::SetCapture(window_);
        }
        return 0;
    }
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
        width_ = scaled(360);
        height_ = scaled(410);
        rebuild_fonts();
        if (address_label_ != nullptr) {
            ::SetWindowPos(address_label_, nullptr, scaled(20), scaled(94),
                           width_ - scaled(40), scaled(32), SWP_NOZORDER | SWP_NOACTIVATE);
        }
        close_rect_ = RECT{width_ - scaled(38), scaled(4), width_ - scaled(6), scaled(36)};
        copy_rect_ = RECT{width_ / 2 - scaled(64), height_ - scaled(48),
                          width_ / 2 + scaled(64), height_ - scaled(16)};
        if (copy_button_ != nullptr) {
            ::SetWindowPos(copy_button_, nullptr, copy_rect_.left, copy_rect_.top,
                           copy_rect_.right - copy_rect_.left,
                           copy_rect_.bottom - copy_rect_.top,
                           SWP_NOZORDER | SWP_NOACTIVATE);
        }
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
