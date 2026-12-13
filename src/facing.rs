//! FACING = Terry's own 1-on-1 logic: he doesn't turn at once for everything. Nothing here runs per frame outside
//! the forward roll's own status:
//! - Terry's "where is the opponent" value (OPPONENT_LR_1ON1) is updated only where HIS code updates it (his TURN_DASH
//!   Pre, ...), so like him Ash dashes the way the stick points after landing / a side-B behind the opponent, and turns
//!   once the action is over: his idle (Terry's WAIT loop) starts TURN_AUTO when that value differs from his facing -
//!   his turn motion, still actionable. (Refreshing it every frame and turning him on landings made the idle
//!   auto-turn at once, flipping his facing before a buffered direction was read.)
//! - FORWARD ROLL: KOF's forward evasion doesn't turn round like Terry's roll, so escape_f's motion_list TURN flag
//!   (0x1) is cleared (0x84). The game still reverses his facing when the forward roll ends (as it expects for Terry's
//!   roll, which ends turned round), so his idle would see the opponent "behind" and play his turn although he ended
//!   the roll facing them. The ROLL'S OWN LOOP keeps the facing it started with every frame, before the common roll
//!   code reads what comes next, so a roll / dash buffered out of it is chosen against his real facing (restoring it
//!   in the roll's End came too late: the next action had already been chosen). The idle's Pre checks it once more
//!   (in case the game flips it on the way out); a roll that really took him past the opponent still gets the idle's
//!   animated turn, and a roll pressed then is re-chosen below.
//! - A ROLL STARTED WITH THE OPPONENT BEHIND HIM (from a shield raised before he turned, out of a forward roll) would
//!   be chosen against his old facing: a roll toward the opponent came out as a back handspring INTO them. Its Pre
//!   faces them and makes it the other roll - the same way across the stage - before the roll starts: rolling on away
//!   from an opponent he has just rolled past = the back dodge, facing them.
//! - IDLE WITH A DIRECTION PENDING: Terry's WAIT Pre refreshes that value and goes straight to TURN_AUTO (facing
//!   reversed at once) when the opponent is behind. Anything that ends into the idle with a direction held / a dash
//!   buffered (e.g. an aerial landing behind the opponent) skips that turn - the common idle Pre - so the input is
//!   used with his current facing, like Terry's own end-lag windows; he turns once he stops. With nothing pressed:
//!   Terry's Pre (the auto-turn).
use smash::{app::lua_bind::*, lib::{lua_const::*, L2CValue}, lua2cpp::*};
use smashline::*;

use crate::common::*;

/// the facing each player's forward / back roll started with
static mut ROLL_LR: [f32; ENTRIES] = [0.0; ENTRIES];

/// the facing the forward roll started with
unsafe fn keep_roll_facing(boma: Boma) {
    let lr = ROLL_LR[entry(boma)];
    if lr != 0.0 {
        face(boma, lr);
    }
}

/// idle Pre: a direction held / a dash, walk or turn input pending -> the common idle Pre (no auto-turn), else Terry's
unsafe extern "C" fn wait_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if StatusModule::prev_status_kind(boma, 0) == *FIGHTER_STATUS_KIND_ESCAPE_F {
        keep_roll_facing(boma);
    }
    let cat = ControlModule::get_command_flag_cat(boma, 0);
    let moves = *FIGHTER_PAD_CMD_CAT1_FLAG_DASH | *FIGHTER_PAD_CMD_CAT1_FLAG_TURN_DASH | *FIGHTER_PAD_CMD_CAT1_FLAG_WALK
        | *FIGHTER_PAD_CMD_CAT1_FLAG_TURN;
    if cat & moves != 0 || ControlModule::get_stick_x(boma).abs() > STICK_X {
        if fighter.status_pre_Wait_check_interrupt().get_bool() {
            return 1.into();
        }
        return fighter.status_pre_Wait();
    }
    original_status(Pre, fighter, *FIGHTER_STATUS_KIND_WAIT)(fighter)
}

/// roll Pre: the opponent behind him -> face them, the other roll (same world direction)
unsafe fn roll_pre(fighter: &mut L2CFighterCommon, kind: i32, other: i32) -> L2CValue {
    let boma = fighter.module_accessor;
    let lr = PostureModule::lr(boma);
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND && opponent_side(boma) == Some(-lr) {
        face(boma, -lr);
        StatusModule::set_status_kind_interrupt(boma, other);
        return 1.into();
    }
    ROLL_LR[entry(boma)] = lr;
    original_status(Pre, fighter, kind)(fighter)
}

unsafe extern "C" fn escape_f_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    roll_pre(fighter, *FIGHTER_STATUS_KIND_ESCAPE_F, *FIGHTER_STATUS_KIND_ESCAPE_B)
}

/// the forward roll = the common one (status_EscapeF), its loop holding the facing it started with
unsafe extern "C" fn escape_f_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.status_EscapeF_Sub();
    fighter.sub_shift_status_main(L2CValue::Ptr(escape_f_loop as *const () as _))
}

unsafe extern "C" fn escape_f_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    keep_roll_facing(fighter.module_accessor);
    fighter.status_EscapeF_Main()
}

unsafe extern "C" fn escape_b_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    roll_pre(fighter, *FIGHTER_STATUS_KIND_ESCAPE_B, *FIGHTER_STATUS_KIND_ESCAPE_F)
}

pub fn install(agent: &mut Agent) {
    agent
        .status(Pre, *FIGHTER_STATUS_KIND_WAIT, wait_pre)
        .status(Pre, *FIGHTER_STATUS_KIND_ESCAPE_F, escape_f_pre)
        .status(Main, *FIGHTER_STATUS_KIND_ESCAPE_F, escape_f_main)
        .status(Pre, *FIGHTER_STATUS_KIND_ESCAPE_B, escape_b_pre);
}
