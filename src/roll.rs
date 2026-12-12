//! FORWARD ROLL: it only turns him if he dodges behind somebody. The game turns a fighter round after a forward roll
//! (Terry's motion turns during the roll); Ash's motion (KOF's forward evasion) doesn't, so his facing is kept through
//! the roll, and when it ends he only turns - with his own turn motion (TURN status) - if the nearest opponent is now
//! behind him.
use smash::{app::lua_bind::*, lib::lua_const::*, lua2cpp::*};

use crate::common::*;

/// his facing when the roll began (0 = not rolling)
static mut ROLL_LR: [f32; ENTRIES] = [0.0; ENTRIES];

pub unsafe fn frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let st = StatusModule::status_kind(boma);
    if st == *FIGHTER_STATUS_KIND_ESCAPE_F {
        if ROLL_LR[e] == 0.0 {
            ROLL_LR[e] = PostureModule::lr(boma);
        }
        face(boma, ROLL_LR[e]);
        return;
    }
    if ROLL_LR[e] == 0.0 {
        return;
    }
    let lr = std::mem::take(&mut ROLL_LR[e]);
    // not hit / grabbed out of it: opponent behind him -> from a plain stand his turn (TURN status, his own turn
    // motion), out of a buffered action he faces them at once; otherwise he keeps his own facing
    if !hurt(st) {
        let behind = opponent_side(boma) == Some(-lr);
        if st == *FIGHTER_STATUS_KIND_WAIT && !in_air(boma) && behind {
            face(boma, lr);
            fighter.change_status(FIGHTER_STATUS_KIND_TURN.into(), false.into());
        } else {
            face(boma, if behind { -lr } else { lr });
        }
    }
}
