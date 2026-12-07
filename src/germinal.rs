//! SIDE-B: Ash's own status in place of Terry's four side-B statuses (Burn Knuckle, Crack Shoot and their
//! command-input versions). Stick back at the start = he turns round and goes that way.
//!
//! GROUND = GERMINAL CAPRICE: he dashes forward in KOF's forward-evasion lunge (seen all the way, the motion's Trans
//! = the travel: 30, held 45), rises out of it into VENTOSE_01's arm raise and the flame rises round him with the arm
//! (hit f26-31). B still held at f4 = the high version: farther, stronger. Intangible deep in the lunge (G_XLU).
//! (ModelModule::set_alpha never faded his model, it only flashed it white - no vanish effect.)
//!
//! AIR = AIR DASH (Shun'ei's dive anim): speed-driven (no Trans) so the momentum carries into what cancels it; once
//! per airtime; cancels from f8 into up-B (carrying part of the speed) or an aerial (which LOCKS up-B until the
//! ground / a ledge / a d-air that hits); right after a ground jump it pulls him down and the landing slides
//! (wavedash).
use smash::{app::{lua_bind::*, GroundCorrectKind, HitStatus}, hash40, lib::{lua_const::*, L2CValue}, lua2cpp::*,
            phx::*};
use smash_script::*;
use smashline::*;

use crate::common::*;

static mut G_AIR: [bool; ENTRIES] = [false; ENTRIES];
static mut G_HIGH: [bool; ENTRIES] = [false; ENTRIES];
static mut G_DECIDED: [bool; ENTRIES] = [false; ENTRIES];
/// the strike connected: his travel stopped (no sideways drift after a hit)
static mut G_STOPPED: [bool; ENTRIES] = [false; ENTRIES];
/// air dash: used this airtime / up-B locked / wavedash version / landing slide speed to apply / speed for up-B
static mut AD_USED: [bool; ENTRIES] = [false; ENTRIES];
static mut AD_LOCK: [bool; ENTRIES] = [false; ENTRIES];
static mut AD_WAVE: [bool; ENTRIES] = [false; ENTRIES];
static mut AD_SLIDE: [f32; ENTRIES] = [0.0; ENTRIES];
static mut AD_CARRY: [f32; ENTRIES] = [0.0; ENTRIES];
/// frames since a ground jump began (99 = not just jumped)
static mut JUMP_AGE: [i32; ENTRIES] = [99; ENTRIES];

/// share of the dash speed carried into up-B, and its brake per frame
const CARRY_SHARE: f32 = 0.75;
pub const CARRY_BRAKE: f32 = 0.07;

// Germinal (motion frames of d01specialsgerminal)
const G_DECIDE: f32 = 4.0;
/// the tap version plays the same motion faster than the held one; the held one
/// switches back to 1.0 at G_DECIDE
const G_TAP_RATE: f32 = 1.3;
/// intangible [XLU.0, XLU.1): the deepest part of the lunge (was f8-19 while he was hidden)
const G_XLU: (f32, f32) = (7.0, 13.0);

// air dash (motion frames of d01specialairsdash): full speed to AD_FULL, eased to AD_EXIT by AD_EASE
const AD_SPEED: f32 = 2.6;
const AD_EXIT: f32 = 1.0;
const AD_FULL: f32 = 8.0;
const AD_EASE: f32 = 14.0;
const AD_CANCEL: f32 = 8.0;
/// wavedash: within the first 2 frames of a ground jump (JUMP_AGE 0 / 1)
const WAVE_WINDOW: i32 = 1;
const WAVE_DROP: f32 = 4.0;
const WAVE_SLIDE: f32 = 2.0;

unsafe fn is_side_b(st: i32) -> bool {
    [*FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_B, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_S_COMMAND,
     *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_B_COMMAND].contains(&st)
}

/// read once by Nivose: the speed carried from an air dash cancelled into up-B (0 otherwise)
pub unsafe fn take_carry(boma: Boma) -> f32 {
    std::mem::take(&mut AD_CARRY[entry(boma)])
}

pub unsafe fn up_b_locked(boma: Boma) -> bool {
    AD_LOCK[entry(boma)] && in_air(boma)
}

unsafe fn g_motion(e: usize) -> &'static str {
    if G_HIGH[e] { "special_s_germinal_h" } else { "special_s_germinal" }
}

unsafe fn restore_air_limits(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let xs = WorkModule::get_param_float(boma, hash40("air_speed_x_stable"), 0);
    let ys = WorkModule::get_param_float(boma, hash40("air_speed_y_stable"), 0);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, xs, 0.0);
    sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, ys);
}

// ================================================================ status
unsafe extern "C" fn side_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    own_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_S, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_S)
}

unsafe extern "C" fn side_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    G_AIR[e] = in_air(boma);
    G_HIGH[e] = false;
    G_DECIDED[e] = false;
    G_STOPPED[e] = false;
    AD_WAVE[e] = false;
    turn_if_back(boma);
    if G_AIR[e] {
        if AD_USED[e] {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
            return 1.into();
        }
        AD_USED[e] = true;
        AD_WAVE[e] = JUMP_AGE[e] <= WAVE_WINDOW;
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        MotionModule::change_motion(boma, Hash40::new("special_air_s_dash"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION);
        MotionModule::change_motion(boma, Hash40::new(g_motion(e)), 0.0, G_TAP_RATE, false, 0.0, false, false);
        set_motion_dir(boma);
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(side_loop as *const () as _))
}

unsafe extern "C" fn side_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    if G_AIR[entry(fighter.module_accessor)] { air_dash_loop(fighter) } else { germinal_loop(fighter) }
}

unsafe fn germinal_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let frame = MotionModule::frame(boma);
    if in_air(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    if !G_DECIDED[e] && frame >= G_DECIDE {
        G_DECIDED[e] = true;
        if special_held(boma) {
            G_HIGH[e] = true;
            MotionModule::change_motion_inherit_frame(boma, Hash40::new(g_motion(e)), -1.0, 1.0, 0.0, false, false);
            set_motion_dir(boma);
        }
    }
    // a hit (or shield) plants him: the motion's travel (incl. the end drift) is switched off
    if !G_STOPPED[e] && contact(boma) {
        G_STOPPED[e] = true;
        KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_MOTION);
    }
    let xlu = frame >= G_XLU.0 && frame < G_XLU.1;
    HitModule::set_whole(boma, HitStatus(if xlu { *HIT_STATUS_XLU } else { *HIT_STATUS_NORMAL }), 0);
    if MotionModule::is_end(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        return 1.into();
    }
    0.into()
}

unsafe fn air_dash_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let frame = MotionModule::frame(boma);
    let lr = PostureModule::lr(boma);
    let dashing = frame < AD_EASE;
    let speed = if frame < AD_FULL { AD_SPEED } else if dashing {
        AD_SPEED + (AD_EXIT - AD_SPEED) * (frame - AD_FULL) / (AD_EASE - AD_FULL)
    } else { AD_EXIT };
    // landed: the dash speed becomes a slide (the wavedash; any landing mid-dash slides a little)
    if !in_air(boma) {
        AD_SLIDE[e] = lr * if AD_WAVE[e] { WAVE_SLIDE } else if dashing { speed * 0.6 } else { 0.0 };
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
        return 1.into();
    }
    if dashing {
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, AD_SPEED + 0.5, 0.0);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, speed * lr, 0.0);
        if AD_WAVE[e] {
            sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, WAVE_DROP);
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -WAVE_DROP);
        } else {
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        }
    } else if frame < AD_EASE + 1.0 {
        restore_air_limits(fighter);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, AD_EXIT * lr, 0.0);
    }
    if frame >= AD_CANCEL && !StopModule::is_stop(boma) {
        let cat = ControlModule::get_command_flag_cat(boma, 0);
        if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_HI != 0 && !crate::nivose::up_b_locked(boma) {
            exit_dash(fighter, speed * lr);
            AD_CARRY[e] = speed * lr * CARRY_SHARE;
            fighter.change_status(FIGHTER_STATUS_KIND_SPECIAL_HI.into(), true.into());
            return 1.into();
        }
        if let Some(k) = aerial_input(boma, cat) {
            exit_dash(fighter, speed * lr);
            AD_LOCK[e] = true;
            ControlModule::set_attack_air_kind(boma, k);
            fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_AIR.into(), true.into());
            return 1.into();
        }
    }
    if MotionModule::is_end(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    0.into()
}

/// leaving the dash early: normal limits, the speed kept up to the air max
unsafe fn exit_dash(fighter: &mut L2CFighterCommon, vx: f32) {
    restore_air_limits(fighter);
    let xs = WorkModule::get_param_float(fighter.module_accessor, hash40("air_speed_x_stable"), 0);
    sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, vx.clamp(-xs, xs), 0.0);
}

/// leaving the status any way (hit, ledge, cancel): hittable again, normal air limits
unsafe extern "C" fn side_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    HitModule::set_whole(fighter.module_accessor, HitStatus(*HIT_STATUS_NORMAL), 0);
    if in_air(fighter.module_accessor) {
        restore_air_limits(fighter);
    }
    0.into()
}

/// every frame: air dash once per airtime, the up-B lock, the landing slide, the jump age
unsafe extern "C" fn side_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let st = StatusModule::status_kind(boma);
    let air = in_air(boma);
    if !air || st == *FIGHTER_STATUS_KIND_CLIFF_CATCH || st == *FIGHTER_STATUS_KIND_CLIFF_WAIT {
        AD_USED[e] = false;
        AD_LOCK[e] = false;
    }
    if AD_LOCK[e] && st == *FIGHTER_STATUS_KIND_ATTACK_AIR && MotionModule::motion_kind(boma) == hash40("attack_air_lw")
        && (AttackModule::is_infliction_status(boma, *COLLISION_KIND_MASK_HIT)
            || AttackModule::is_infliction(boma, *COLLISION_KIND_MASK_HIT))
    {
        AD_LOCK[e] = false;
    }
    if air && AD_USED[e] && !is_side_b(st) {
        WorkModule::unable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S);
    }
    if AD_LOCK[e] {
        WorkModule::unable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI);
    }
    // the slide is applied once the landing status itself runs
    if AD_SLIDE[e] != 0.0 {
        if st == *FIGHTER_STATUS_KIND_LANDING || st == *FIGHTER_STATUS_KIND_LANDING_LIGHT {
            sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, AD_SLIDE[e], 0.0);
            AD_SLIDE[e] = 0.0;
        } else if !is_side_b(st) {
            AD_SLIDE[e] = 0.0;
        }
    }
    if st == *FIGHTER_STATUS_KIND_JUMP && StatusModule::prev_status_kind(boma, 0) == *FIGHTER_STATUS_KIND_JUMP_SQUAT {
        JUMP_AGE[e] = if MotionModule::frame(boma) < 1.0 { 0 } else { (JUMP_AGE[e] + 1).min(99) };
    } else if !is_side_b(st) {
        JUMP_AGE[e] = 99;
    }
}

// ================================================================ scripts
/// the LEFT arm swings up in front f26-28 and overhead f29-31 while the flame rises round him: the raised arm + his
/// body (hip sphere 7 = feet to head). Launches up
unsafe fn germinal_boxes(agent: &mut L2CAgentBase, high: bool) {
    at(agent, 26.0);
    if macros::is_excute(agent) {
        let base = if high { punch(11.0, 80, 85, 0, 65, *ATTACK_SOUND_LEVEL_L) }
                   else { punch(8.0, 80, 80, 0, 60, *ATTACK_SOUND_LEVEL_L) };
        let h = H { snd: *COLLISION_SOUND_ATTR_FIRE, reg: *ATTACK_REGION_ENERGY, ..base };
        arm(agent, 0, "l", h, 4.5);
        atk(agent, 2, "hip", h, 7.0, 0.0, 0.0, 0.0);
    }
    at(agent, 32.0);
    clear(agent);
}
unsafe extern "C" fn game_germinal(agent: &mut L2CAgentBase) { germinal_boxes(agent, false); }
unsafe extern "C" fn game_germinal_h(agent: &mut L2CAgentBase) { germinal_boxes(agent, true); }

unsafe extern "C" fn effect_germinal(agent: &mut L2CAgentBase) {
    fire_on(agent, 21.0, "footl", 0.0, 0.0, 0.7);   // green flame at his feet as he rises out of the lunge
    fire_on(agent, 21.0, "footr", 0.0, 0.0, 0.7);
    fire_on(agent, 25.0, "hip", 0.0, 0.0, 1.1);     // the pillar rising round him
    trail(agent, 26.0, "arml", 6, false);
    fire_on(agent, 27.0, "handl", 0.0, 0.0, 1.0);
    trail_off(agent, 32.0);
}
/// voice: "Germinal Caprice" (vc_dolly_special_sf01; the held one = his EX call, sf02)
unsafe fn germinal_sound(agent: &mut L2CAgentBase, vc: &str) {
    se(agent, 2.0, vc);
    se(agent, 2.0, "se_dolly_swing_m");
    se(agent, 26.0, "se_dolly_swing_l");
}
unsafe extern "C" fn sound_germinal(agent: &mut L2CAgentBase) { germinal_sound(agent, "vc_dolly_special_sf01"); }
unsafe extern "C" fn sound_germinal_h(agent: &mut L2CAgentBase) { germinal_sound(agent, "vc_dolly_special_sf02"); }
unsafe extern "C" fn expression_germinal(agent: &mut L2CAgentBase) { expr(agent, 26.0, true); }

unsafe extern "C" fn effect_airdash(agent: &mut L2CAgentBase) { fx_speedline(agent, 1.0, 9.0, -2.0, 0.0, 0.0, 0.8); }
unsafe extern "C" fn sound_airdash(agent: &mut L2CAgentBase) { se(agent, 1.0, "se_dolly_swing_s"); }

pub fn install(agent: &mut Agent) {
    install_status(agent, &[*FIGHTER_STATUS_KIND_SPECIAL_S, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_B,
                            *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_S_COMMAND, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_B_COMMAND],
                   side_pre, side_main, side_end);
    agent.on_line(Main, side_frame);
    install_acmd(agent, "specialsgerminal", game_germinal, effect_germinal, sound_germinal, expression_germinal);
    install_acmd(agent, "specialsgerminalh", game_germinal_h, effect_germinal, sound_germinal_h, expression_germinal);
    install_acmd(agent, "specialairsdash", no_script, effect_airdash, sound_airdash, no_script);
}
