#pragma once

#include <cstdint>

namespace suborno::platform::windows::standalone {

// Marks intentional key events injected by Suborno's on-screen keyboard.
// The standalone low-level keyboard hook accepts only this tagged injected
// input; all other injected traffic is ignored to prevent feedback loops.
inline constexpr std::uintptr_t osk_injected_key_tag = 0x534F534B;

}  // namespace suborno::platform::windows::standalone
