#pragma once

#include <Windows.h>

#include <string>

namespace suborno::platform::windows::app {

class SyncTypeWindow final {
  public:
    SyncTypeWindow() = default;
    ~SyncTypeWindow();
    SyncTypeWindow(const SyncTypeWindow&) = delete;
    SyncTypeWindow& operator=(const SyncTypeWindow&) = delete;

    bool create(HINSTANCE instance);
    void destroy();
    void show();
    void hide();
    bool visible() const noexcept;
    void refresh_theme();

  private:
    static LRESULT CALLBACK window_proc(HWND window, UINT message, WPARAM w_param, LPARAM l_param);
    LRESULT handle_message(UINT message, WPARAM w_param, LPARAM l_param);
    void refresh_network_info();
    void copy_address();
    void paint(HDC device_context);
    void rebuild_fonts();
    int scaled(int pixels) const noexcept;

    HINSTANCE instance_ = nullptr;
    HWND window_ = nullptr;
    HWND address_label_ = nullptr;
    HWND copy_button_ = nullptr;
    HFONT heading_font_ = nullptr;
    HFONT message_font_ = nullptr;
    HFONT address_font_ = nullptr;
    UINT dpi_ = 96;
    int width_ = 360;
    int height_ = 410;
    std::wstring local_ip_ = L"127.0.0.1";
    std::wstring status_text_;
    bool copy_hover_ = false;
    bool dragging_ = false;
    POINT drag_cursor_{};
    POINT drag_window_{};
    RECT close_rect_{};
    RECT copy_rect_{};
};

}  // namespace suborno::platform::windows::app
