//! What may start, decided where the game itself asks: the per-fighter check callbacks in fighter.global_table. They
//! run at the moment an input is read, so nothing slips through on the frame a status changes (a term shut once per
//! frame does: the new status opens its terms again before the next check).
//! - COMMAND INPUTS: Terry's command checks (his command specials, command normals and the GO supers Buster Wolf /
//!   Power Geyser) are left in place but see those transitions shut, so the stick motions give the plain moves. The
//!   up-B charge input (SPECIAL_HI_COMMAND) stays. A GO super that started anyway is left on the next frame.
//! - SIDE-B: once per airtime in the air (germinal.rs); UP-B: none after a ground up-B until he lands (nivose.rs).
//! Ash's own code that starts specials directly asks special_allowed first.
use smash::{app::lua_bind::*, lib::{lua_const::*, L2CValue}, lua2cpp::*};
use smashline::*;

use crate::common::*;

type Check = unsafe extern "C" fn(&mut L2CFighterCommon) -> L2CValue;

/// global_table slots: Terry's command checks (0x3C = the special-command check, the others his ground / air
/// command and super checks), side-B and up-B start checks
const SPECIAL_COMMAND: [i32; 4] = [0x2B, 0x34, 0x3C, 0x50];
const CHECK_SPECIAL_S: i32 = 0x39;
const CHECK_SPECIAL_HI: i32 = 0x3A;

/// the callbacks found in each slot (Terry's; the same functions for every Terry), chained to after our check
static mut ORIG: [usize; 6] = [0; 6];

unsafe fn shut_commands(boma: Boma) {
    for term in [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SUPER_SPECIAL, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SUPER_SPECIAL2,
                 *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N_COMMAND,
                 *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_N2_COMMAND,
                 *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S_COMMAND,
                 *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_LW_COMMAND,
                 *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_COMMAND_623NB,
                 *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_ATTACK_COMMAND1] {
        WorkModule::unable_transition_term(boma, term);
    }
}

unsafe fn chain(fighter: &mut L2CFighterCommon, i: usize, default: bool) -> L2CValue {
    if ORIG[i] == 0 {
        return default.into();
    }
    let orig: Check = std::mem::transmute(ORIG[i]);
    orig(fighter)
}

unsafe fn command(fighter: &mut L2CFighterCommon, i: usize) -> L2CValue {
    shut_commands(fighter.module_accessor);
    chain(fighter, i, false)
}
unsafe extern "C" fn command_0(fighter: &mut L2CFighterCommon) -> L2CValue { command(fighter, 0) }
unsafe extern "C" fn command_1(fighter: &mut L2CFighterCommon) -> L2CValue { command(fighter, 1) }
unsafe extern "C" fn command_2(fighter: &mut L2CFighterCommon) -> L2CValue { command(fighter, 2) }
unsafe extern "C" fn command_3(fighter: &mut L2CFighterCommon) -> L2CValue { command(fighter, 3) }

unsafe extern "C" fn special_s(fighter: &mut L2CFighterCommon) -> L2CValue {
    if crate::germinal::air_dash_used(fighter.module_accessor) {
        return false.into();
    }
    chain(fighter, 4, true)
}

unsafe extern "C" fn special_hi(fighter: &mut L2CFighterCommon) -> L2CValue {
    if crate::nivose::locked(fighter.module_accessor) {
        return false.into();
    }
    chain(fighter, 5, true)
}

/// for Ash's own cancels (they change status directly): may this special start now?
pub unsafe fn special_allowed(boma: Boma, kind: i32) -> bool {
    !(kind == *FIGHTER_STATUS_KIND_SPECIAL_S && crate::germinal::air_dash_used(boma)
      || kind == *FIGHTER_STATUS_KIND_SPECIAL_HI && crate::nivose::locked(boma))
}

/// every frame: our callbacks in his global table (Terry's agent sets its own when the fighter is made), and the
/// command terms shut for status code that checks them itself
pub unsafe fn frame(fighter: &mut L2CFighterCommon) {
    let gates: [(i32, Check); 6] = [(SPECIAL_COMMAND[0], command_0), (SPECIAL_COMMAND[1], command_1),
                                    (SPECIAL_COMMAND[2], command_2), (SPECIAL_COMMAND[3], command_3),
                                    (CHECK_SPECIAL_S, special_s), (CHECK_SPECIAL_HI, special_hi)];
    for (i, (slot, ours)) in gates.into_iter().enumerate() {
        let ours = ours as usize;
        let cur = if fighter.global_table[slot].get_bool() { fighter.global_table[slot].get_ptr() as usize } else { 0 };
        if cur != ours {
            if cur != 0 {
                ORIG[i] = cur;
            }
            fighter.global_table[slot].assign(&L2CValue::Ptr(ours as _));
        }
    }
    shut_commands(fighter.module_accessor);
}

unsafe extern "C" fn super_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(fighter.module_accessor, smash::app::SituationKind(*SITUATION_KIND_NONE),
                                *FIGHTER_KINETIC_TYPE_UNIQ, *GROUND_CORRECT_KIND_KEEP as u32,
                                smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE), true,
                                *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG, *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
                                *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT, 0);
    0.into()
}

/// Power Geyser / Buster Wolf: left at once
unsafe extern "C" fn super_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    leave_next_frame(fighter)
}

pub fn install(agent: &mut Agent) {
    install_status(agent, &[*FIGHTER_DOLLY_STATUS_KIND_SUPER_SPECIAL, *FIGHTER_DOLLY_STATUS_KIND_SUPER_SPECIAL2],
                   super_pre, super_main, status_none);
}
