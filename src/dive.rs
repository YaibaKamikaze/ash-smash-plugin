//! AIR DOWN-B = DIVE KICK (runs in the SPECIAL_LW status when it starts in the air; genie.rs dispatches).
//! He goes down quickly with a hitbox that doesn't spike; a stored double jump cancels it; it sticks to ledges.
//! Anim = Shun'ei's air thrust down (SHU_SPM_SURASUTABIZYON_SITA_00) at KOF speed: the left leg kicks straight down while the right arm rises; that kick pose is held all
//! the way down (only the kick - KOF's fist touch at its end is not used); landing = Ash's own air landing.
//! - HOVER f0-DIVE_START: gravity off, a little of his drift kept;
//! - DROP: straight down at DIVE_SPEED, hitbox on the kicking leg only; a jump (if he still has his double jump)
//!   cancels it into the double jump; ledges are grabbed;
//! - LAND: special_lw_dive_land (no hitbox) -> WAIT.
//! - BOUNCE: the kick connecting
//!   (hit or shield) ends the drop - no jump cancel then; once the hitstop is over he pops up BOUNCE_Y with his double
//!   jump's motion (his air jump is NOT used), can act from BOUNCE_ACT, and falls normally from the apex.
use smash::{app::{lua_bind::*, GroundCliffCheckKind, GroundCorrectKind}, lib::{lua_const::*, L2CValue}, lua2cpp::*,
            phx::*};
use smash_script::*;
use smashline::*;

use crate::common::*;

/// 0 hover, 1 drop, 2 landed, 3 bounce
static mut PHASE: [u8; ENTRIES] = [0; ENTRIES];
/// bounce frames since the hitstop ended (-1 = still in hitstop)
static mut BOUNCE_T: [i32; ENTRIES] = [-1; ENTRIES];
static mut DRIFT: [f32; ENTRIES] = [0.0; ENTRIES];

/// motion frames of d03specialairlwdive: the slam starts (= the drop), the slam pose to hold
const DIVE_START: f32 = 13.0;
const DIVE_HOLD: f32 = 21.0;
const DIVE_SPEED: f32 = 3.4;
/// share of his air speed kept as drift
const DRIFT_KEEP: f32 = 0.3;
/// bounce: rise speed, frames before he can act
const BOUNCE_Y: f32 = 1.7;
const BOUNCE_ACT: i32 = 10;

pub unsafe fn main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    PHASE[e] = 0;
    DRIFT[e] = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) * DRIFT_KEEP;
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
    MotionModule::change_motion(boma, Hash40::new("special_air_lw_dive"), 0.0, 1.0, false, 0.0, false, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(dive_loop as *const () as _))
}

unsafe fn land(fighter: &mut L2CFighterCommon, e: usize) {
    let boma = fighter.module_accessor;
    PHASE[e] = 2;
    AttackModule::clear_all(boma);
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    MotionModule::change_motion(boma, Hash40::new("special_lw_dive_land"), 0.0, 1.0, false, 0.0, false, false);
}

unsafe fn bounce(fighter: &mut L2CFighterCommon, e: usize) -> L2CValue {
    let boma = fighter.module_accessor;
    if StopModule::is_stop(boma) {
        return 0.into();
    }
    if !in_air(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
        return 1.into();
    }
    if BOUNCE_T[e] < 0 {
        AttackModule::clear_all(boma);
        macros::AFTER_IMAGE_OFF(fighter, 3);
        MotionModule::change_motion(boma, Hash40::new("jump_aerial_f"), 0.0, 1.0, false, 0.0, false, false);
        let ys = WorkModule::get_param_float(boma, smash::hash40("air_speed_y_stable"), 0);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, ys);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, BOUNCE_Y);
    }
    BOUNCE_T[e] += 1;
    if BOUNCE_T[e] >= BOUNCE_ACT {
        let cat = ControlModule::get_command_flag_cat(boma, 0);
        if let Some(k) = aerial_input(boma, cat) {
            ControlModule::set_attack_air_kind(boma, k);
            fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_AIR.into(), true.into());
            return 1.into();
        }
        if cat & (*FIGHTER_PAD_CMD_CAT1_FLAG_JUMP_BUTTON | *FIGHTER_PAD_CMD_CAT1_FLAG_JUMP) != 0 && jumps_left(boma) {
            fighter.change_status(FIGHTER_STATUS_KIND_JUMP_AERIAL.into(), true.into());
            return 1.into();
        }
        if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_AIR_ESCAPE != 0 {
            fighter.change_status(FIGHTER_STATUS_KIND_ESCAPE_AIR.into(), true.into());
            return 1.into();
        }
        if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_HI != 0 && !crate::nivose::up_b_locked(boma) {
            fighter.change_status(FIGHTER_STATUS_KIND_SPECIAL_HI.into(), true.into());
            return 1.into();
        }
    }
    // the apex: the normal fall takes over
    if KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN) <= 0.0 {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe fn jumps_left(boma: Boma) -> bool {
    WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT)
        < WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX)
}

unsafe extern "C" fn dive_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let frame = MotionModule::frame(boma);
    if PHASE[e] == 3 {
        return bounce(fighter, e);
    }
    if PHASE[e] == 2 {
        if in_air(boma) {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
            return 1.into();
        }
        if MotionModule::is_end(boma) {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
            return 1.into();
        }
        return 0.into();
    }
    if !in_air(boma) {
        land(fighter, e);
        return 0.into();
    }
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, DRIFT[e], 0.0);
    if PHASE[e] == 0 {
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        if frame >= DIVE_START {
            PHASE[e] = 1;
            sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, DIVE_SPEED);
        }
        return 0.into();
    }
    // the drop
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -DIVE_SPEED);
    if frame >= DIVE_HOLD {
        MotionModule::set_frame(boma, DIVE_HOLD, false);
        MotionModule::set_rate(boma, 0.0);
    }
    // the kick connected: bounce instead (no jump cancel)
    if contact(boma) {
        PHASE[e] = 3;
        BOUNCE_T[e] = -1;
        return 0.into();
    }
    // jump cancel: read the input directly (the game's air-jump transition check stays shut inside a special)
    let cat = ControlModule::get_command_flag_cat(boma, 0);
    if cat & (*FIGHTER_PAD_CMD_CAT1_FLAG_JUMP_BUTTON | *FIGHTER_PAD_CMD_CAT1_FLAG_JUMP) != 0 && jumps_left(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_JUMP_AERIAL.into(), true.into());
        return 1.into();
    }
    GroundModule::set_cliff_check(boma, GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES));
    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }
    0.into()
}

/// leaving the dive any way: normal air limits again
pub unsafe fn end(fighter: &mut L2CFighterCommon) {
    if in_air(fighter.module_accessor) {
        let ys = WorkModule::get_param_float(fighter.module_accessor, smash::hash40("air_speed_y_stable"), 0);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, ys);
    }
}

// ---------------------------------------------------------------- scripts
/// the kick only: the left foot + shin pointing down; sends up-forward, never down (no spike)
unsafe extern "C" fn game_dive(agent: &mut L2CAgentBase) {
    at(agent, DIVE_START);
    if macros::is_excute(agent) {
        leg(agent, 0, "l", kick(9.0, 60, 70, 0, 45, *ATTACK_SOUND_LEVEL_M), 4.5);
    }
}
unsafe extern "C" fn effect_dive(agent: &mut L2CAgentBase) {
    trail(agent, DIVE_START - 1.0, "legl", 6, false);
    fire_on(agent, DIVE_START, "footl", 0.0, 0.0, 0.9);
}
unsafe extern "C" fn sound_dive(agent: &mut L2CAgentBase) {
    se(agent, 1.0, "vc_dolly_special_l02");     // his short Genie call
    se(agent, DIVE_START - 1.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_dive(agent: &mut L2CAgentBase) { expr(agent, DIVE_START, true); }

unsafe extern "C" fn effect_land(agent: &mut L2CAgentBase) {
    trail_off(agent, 1.0);
    dust(agent, 1.0, 0.0);
}

pub fn install(agent: &mut Agent) {
    install_acmd(agent, "specialairlwdive", game_dive, effect_dive, sound_dive, expression_dive);
    install_acmd(agent, "speciallwdiveland", no_script, effect_land, no_script, no_script);
}
