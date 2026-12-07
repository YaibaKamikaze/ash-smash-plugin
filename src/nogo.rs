//! Terry mechanics Ash doesn't have (moveset spec: no GO / command supers): his two GO supers (Buster Wolf = SUPER_SPECIAL,
//! Power Geyser = SUPER_SPECIAL2) can't be entered - their transition terms are shut every frame, and should anything
//! still change into them, the status leaves straight away (WAIT on the ground, FALL in the air).
//! COMMAND INPUTS: every command special / command normal transition shut the same way, so those stick motions
//! give the plain special / attack; only SPECIAL_HI_COMMAND (the down-then-up charge into up-B) stays.
use smash::{app::lua_bind::*, lib::{lua_const::*, L2CValue}, lua2cpp::*};
use smashline::*;

use crate::common::*;

unsafe extern "C" fn frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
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

unsafe extern "C" fn super_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(fighter.module_accessor, smash::app::SituationKind(*SITUATION_KIND_NONE),
                                *FIGHTER_KINETIC_TYPE_UNIQ, *GROUND_CORRECT_KIND_KEEP as u32,
                                smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE), true,
                                *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG, *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
                                *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT, 0);
    0.into()
}

unsafe extern "C" fn super_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let next = if in_air(fighter.module_accessor) { FIGHTER_STATUS_KIND_FALL } else { FIGHTER_STATUS_KIND_WAIT };
    fighter.change_status(next.into(), false.into());
    1.into()
}

pub fn install(agent: &mut Agent) {
    agent.on_line(Main, frame);
    install_status(agent, &[*FIGHTER_DOLLY_STATUS_KIND_SUPER_SPECIAL, *FIGHTER_DOLLY_STATUS_KIND_SUPER_SPECIAL2],
                   super_pre, super_main, status_none);
}
