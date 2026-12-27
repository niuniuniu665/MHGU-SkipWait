#![no_std]

use core::ffi::CStr;

/// sGameControl singleton pointer (language index byte at +0xa5).
const GAME_CONTROL: usize = 0x188ca48;
/// Row index of Abandon Quest in the 13-entry in-quest + menu (the last row).
const ROW_RETIRE: usize = 12;
/// Wait/stage manager singleton (`p1 = *(base + 0x2126498)`), its slot 2
/// (`p2 = *(p1 + 0x3830)`) and the u16 wait counter at `p2 + 0xBC` — the same
/// write the L+R+Right cheat makes to end the settlement wait.
const WAIT_MANAGER: usize = 0x2126498;
const WAIT_SLOT: usize = 0x3830;
const WAIT_COUNT: usize = 0xBC;

#[repr(C)]
struct PauseRow {
    flags: u32,
    text: *const u8,
}

// Order of the game's language folders: jpn, eng, fre, spa, ger, ita, kor, chT, chS.
const LABELS: [&CStr; 9] = [
    c"村へ戻る",
    c"Return to Village",
    c"Retour au village",
    c"Volver a la aldea",
    c"Ins Dorf zurück",
    c"Torna al villaggio",
    c"마을로 돌아가기",
    c"立即返回村莊",
    c"立即返回村庄",
];

#[inline]
unsafe fn read32(addr: usize) -> usize {
    let v = unsafe { *(addr as *const u32) };
    v as usize
}

/// Row label in the game's current language. The language folders are
/// jpn, eng, fre, spa, ger, ita, kor, chT, chS.
fn label() -> &'static CStr {
    let base = forge::mem::text_addr() as usize;
    let control = unsafe { read32(base + GAME_CONTROL) };
    let lang = if control != 0 {
        unsafe { *((control + 0xa5) as *const u8) as usize }
    } else {
        1
    };
    LABELS.get(lang).copied().unwrap_or(LABELS[1])
}

/// Zeroes the u16 wait counter of the game's stage manager (the L+R+Right
/// cheat's write): the settlement wait ends at once.
fn skip_wait() {
    let base = forge::mem::text_addr() as usize;
    let manager = unsafe { read32(base + WAIT_MANAGER) };
    let stage = if manager != 0 { unsafe { read32(manager + WAIT_SLOT) } } else { 0 };
    if stage == 0 {
        forge::log::prelude::error!(
            "[skip-wait] wait manager missing (manager {:08X})",
            manager
        );
        return;
    }
    unsafe { *((stage + WAIT_COUNT) as *mut u16) = 0 };
    forge::log::prelude::error!(
        "[skip-wait] wait skipped (manager {:08X} stage {:08X})",
        manager,
        stage
    );
}

unsafe fn rows(menu: *mut u8) -> Option<*mut PauseRow> {
    if menu.is_null() {
        return None;
    }
    let rows = unsafe { *(menu.add(0xa8) as *const *mut PauseRow) };
    (!rows.is_null()).then_some(rows)
}

unsafe fn is_our_row(menu: *mut u8) -> bool {
    if menu.is_null() || unsafe { *(menu.add(0x4c) as *const u32) } as usize != ROW_RETIRE {
        return false;
    }
    match unsafe { rows(menu) } {
        Some(rows) => unsafe { (*rows.add(ROW_RETIRE)).text == label().as_ptr().cast::<u8>() },
        None => false,
    }
}

/// Row rebuild (vtable slot 0x94, `f_878e80`): once the quest is complete the
/// game greys out the Abandon Quest row (flags 0); show the Return to Village
/// label as an enabled row instead.
#[forge::hook(offset = 0x678e80)]
fn row_refresh(menu: *mut u8) {
    original!(menu);
    unsafe {
        let Some(rows) = rows(menu) else { return };
        let row = &mut *rows.add(ROW_RETIRE);
        if row.flags & 0xff == 0 {
            row.flags = 1;
            row.text = label().as_ptr().cast::<u8>();
        }
    }
}

/// Selected-row dispatch (vtable slot 0x68, `f_877ee0`): selecting our row
/// ends the settlement wait directly (no dialog, no native state machine) and
/// returns 4, the "action done" result the pause menu controller handles by
/// closing the menu.
#[forge::hook(offset = 0x677ee0)]
fn row_action(menu: *mut u8) -> u32 {
    if unsafe { is_our_row(menu) } {
        skip_wait();
        return 4;
    }
    original!(menu)
}

#[forge::entry]
fn start() {
    let base = forge::mem::text_addr();
    forge::install_hook!(base, row_refresh);
    forge::install_hook!(base, row_action);
    forge::log::prelude::error!("[skip-wait] hooks installed, main text = 0x{:08X}", base);
}
