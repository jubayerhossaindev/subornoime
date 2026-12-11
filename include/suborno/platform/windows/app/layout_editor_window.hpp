#pragma once

#include <Windows.h>

#include <functional>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace suborno::platform::windows::app {

class LayoutEditorWindow final {
  public:
    struct Host {
        std::function<std::vector<std::pair<std::string, std::wstring>>()> layouts;
        std::function<std::string()> active_layout_id;
        std::function<std::wstring(std::string_view, std::string_view)> preview;
        std::function<void(const std::string&)> select_layout;
        std::function<bool(const std::string&, const std::string&, std::wstring&)> add_autocorrect_rule;
    };

    LayoutEditorWindow() = default;
    ~LayoutEditorWindow();
    LayoutEditorWindow(const LayoutEditorWindow&) = delete;
    LayoutEditorWindow& operator=(const LayoutEditorWindow&) = delete;

    bool create(HINSTANCE instance, Host host);
    void destroy();
    void show();
    void hide();
    bool visible() const noexcept;
    void refresh_theme();

  private:
    static LRESULT CALLBACK window_proc(HWND window, UINT message, WPARAM w_param, LPARAM l_param);
    LRESULT handle_message(UINT message, WPARAM w_param, LPARAM l_param);
    void create_controls();
    void layout_controls();
    void rebuild_fonts();
    void update_preview();
    void add_rule();
    void paint(HDC device_context);
    int scaled(int pixels) const noexcept;

    HINSTANCE instance_ = nullptr;
    HWND window_ = nullptr;
    std::vector<HWND> layout_buttons_;
    HWND input_edit_ = nullptr;
    HWND preview_label_ = nullptr;
    HWND rule_key_edit_ = nullptr;
    HWND rule_value_edit_ = nullptr;
    HWND add_rule_button_ = nullptr;
    HWND apply_layout_button_ = nullptr;
    HWND close_button_ = nullptr;
    HFONT message_font_ = nullptr;
    HFONT heading_font_ = nullptr;
    HFONT bangla_font_ = nullptr;
    HBRUSH edit_brush_ = nullptr;
    UINT dpi_ = 96;
    int width_ = 560;
    int height_ = 450;
    bool dragging_ = false;
    POINT drag_cursor_{};
    POINT drag_window_{};
    int selected_layout_index_ = 0;
    std::vector<std::pair<std::string, std::wstring>> layouts_;
    std::wstring preview_text_;
    std::wstring status_text_;
    Host host_;
};

}  // namespace suborno::platform::windows::app
