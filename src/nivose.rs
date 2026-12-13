//! UP-B = NIVOSE: Ash's own status in place of Terry's (SPECIAL_HI + his command-input version).
//! - crouch f0-9, take-off f10, the rising kick f11-13, his backflip, then a hand-built flip-out into the fall.
//!   The rise is the motion's Trans.
//! - B still held at the decision frame (just before take-off) -> the _h motion (identical until then, higher rise).
//! - ground version -> FALL at the end, but no second up-B until he lands, grabs a ledge or is hit (NV_LOCK,
//!   refused in gates.rs); air version -> FALL_SPECIAL (landing lag NV_LANDING_LAG).
//! - stick back at the start = turnaround; ledges grabbed after the kick; out of an air dash it carries part of the
//!   dash speed on the STOP energy.
use smash::{app::{lua_bind::*, GroundCliffCheckKind, GroundCorrectKind, SituationKind}, lib::{lua_const::*, L2CValue},
            lua2cpp::*, phx::*};
use smash_script::*;
use smashline::*;

use crate::common::*;

static mut NV_AIR: [bool; ENTRIES] = [false; ENTRIES];
static mut NV_HIGH: [bool; ENTRIES] = [false; ENTRIES];
static mut NV_DECIDED: [bool; ENTRIES] = [false; ENTRIES];
/// a ground up-B took him airborne: no other up-B before the ground / a ledge
static mut NV_LOCK: [bool; ENTRIES] = [false; ENTRIES];
const NV_DECIDE_GROUND: f32 = 8.0;
const NV_DECIDE_AIR: f32 = 4.0;
const NV_TAKEOFF: f32 = 10.0;
/// ledges can be grabbed this many frames after the take-off
const NV_CLIFF_AFTER: f32 = 8.0;
const NV_LANDING_LAG: f32 = 18.0;

unsafe fn nv_motion(e: usize) -> &'static str {
    match (NV_AIR[e], NV_HIGH[e]) {
        (false, false) => "special_hi_nivose",
        (false, true) => "special_hi_nivose_h",
        (true, false) => "special_air_hi_nivose",
        (true, true) => "special_air_hi_nivose_h",
    }
}

unsafe extern "C" fn nivose_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    own_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_HI, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_HI)
}

/// no up-B now: a ground up-B took him airborne
pub unsafe fn locked(boma: Boma) -> bool {
    NV_LOCK[entry(boma)] && in_air(boma)
}

unsafe extern "C" fn nivose_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if locked(boma) {
        return leave_next_frame(fighter);     // refused by gates.rs; only reached through a direct status change
    }
    NV_AIR[e] = in_air(boma);
    NV_HIGH[e] = false;
    NV_DECIDED[e] = false;
    turn_if_back(boma);
    let carry = crate::germinal::take_carry(boma);
    if NV_AIR[e] {
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_AIR);
        if carry != 0.0 {
            // the air dash's speed on the STOP energy, braking to 0 (HDR's air-dodge setup)
            sv_kinetic_energy!(reset_energy, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, ENERGY_STOP_RESET_TYPE_FREE,
                               carry, 0.0, 0.0, 0.0, 0.0);
            KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP);
            sv_kinetic_energy!(set_stable_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
            sv_kinetic_energy!(set_brake, fighter, FIGHTER_KINETIC_ENERGY_ID_STOP, crate::germinal::CARRY_BRAKE, 0.0);
        }
    } else {
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION);
    }
    MotionModule::change_motion(boma, Hash40::new(nv_motion(e)), 0.0, 1.0, false, 0.0, false, false);
    set_motion_dir(boma);
    fighter.sub_shift_status_main(L2CValue::Ptr(nivose_loop as *const () as _))
}

unsafe extern "C" fn nivose_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let frame = MotionModule::frame(boma);
    let air_now = in_air(boma);

    let decide = if NV_AIR[e] { NV_DECIDE_AIR } else { NV_DECIDE_GROUND };
    if !NV_DECIDED[e] && frame >= decide {
        NV_DECIDED[e] = true;
        if special_held(boma) {
            NV_HIGH[e] = true;
            MotionModule::change_motion_inherit_frame(boma, Hash40::new(nv_motion(e)), -1.0, 1.0, 0.0, false, false);
            set_motion_dir(boma);
        }
    }
    // the ground version leaves the floor on the take-off frame (the Trans has no height before it)
    if !NV_AIR[e] && !air_now && frame >= NV_TAKEOFF {
        NV_LOCK[e] = true;
        StatusModule::set_situation_kind(boma, SituationKind(*SITUATION_KIND_AIR), false);
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_AIR);
        set_motion_dir(boma);
        return 0.into();
    }
    if (NV_AIR[e] || frame >= NV_TAKEOFF) && !air_now {
        let land = if NV_AIR[e] { FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL } else { FIGHTER_STATUS_KIND_LANDING };
        fighter.change_status(land.into(), false.into());
        return 1.into();
    }
    let kick_done = frame >= (if NV_AIR[e] { NV_DECIDE_AIR + 2.0 } else { NV_TAKEOFF }) + NV_CLIFF_AFTER;
    if air_now && kick_done {
        GroundModule::set_cliff_check(boma, GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES));
        if fighter.sub_transition_group_check_air_cliff().get_bool() {
            return 1.into();
        }
    }
    if MotionModule::is_end(boma) {
        if NV_AIR[e] {
            WorkModule::set_float(boma, NV_LANDING_LAG, *FIGHTER_INSTANCE_WORK_ID_FLOAT_LANDING_FRAME);
            fighter.change_status(FIGHTER_STATUS_KIND_FALL_SPECIAL.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
        return 1.into();
    }
    0.into()
}

// ---------------------------------------------------------------- scripts (air motions start 4 KOF frames later = off)
/// MULTI-HIT: 3 drags on both legs - the left foot kicks up f11-13, the right leg sweeps up f14-21 - then the launcher
/// at the top of the kick. The drags CARRY by the game's own pull (angle 368 + set_vec_target_pos, Sephiroth's up
/// tilt): each sends whoever it hits to where the NEXT hit's right leg will be when it comes out, in "top" space now
/// (= that leg's measured spot + his rise until then, ground motion f11/14/17/20, the air one 4 frames earlier, the
/// held _h rising faster) - so it also carries small opponents and ones hit from further away to the final hit
/// (angle 367 only pulled them towards the kicking foot while he rose away).
const DRAG_F: [f32; 3] = [11.0, 14.0, 17.0];
/// per drag: target (y, z) for the normal / held rise
const DRAG_TO: [(f32, f32); 3] = [(12.7, 8.5), (16.2, 9.3), (21.8, 7.3)];
const DRAG_TO_H: [(f32, f32); 3] = [(16.5, 8.8), (19.8, 9.6), (25.0, 7.5)];

unsafe fn nivose_boxes(agent: &mut L2CAgentBase, off: f32, high: bool) {
    for (n, f) in DRAG_F.iter().enumerate() {
        at(agent, f - off);
        if macros::is_excute(agent) {
            if n > 0 {
                AttackModule::clear_all(agent.module_accessor);
            }
            let h = H { lag: 0.5, ..kick(if high { 2.5 } else { 2.0 }, 368, 100, 40, 0, *ATTACK_SOUND_LEVEL_M) };
            leg(agent, 0, "l", h, 5.0);
            leg(agent, 2, "r", h, 4.8);
            let (y, z) = if high { DRAG_TO_H[n] } else { DRAG_TO[n] };
            for id in 0..4 {
                AttackModule::set_vec_target_pos(agent.module_accessor, id, Hash40::new("top"), &Vector2f { x: z, y },
                                                 3, false);
            }
        }
    }
    at(agent, 20.0 - off);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        let h = if high { kick(6.0, 85, 125, 0, 75, *ATTACK_SOUND_LEVEL_L) }
                else { kick(4.0, 82, 120, 0, 70, *ATTACK_SOUND_LEVEL_L) };
        leg(agent, 0, "l", h, 5.0);                    // where the drags delivered them
        leg(agent, 2, "r", h, 5.0);
    }
    at(agent, 23.0 - off);
    clear(agent);
}
unsafe extern "C" fn game_nivose(agent: &mut L2CAgentBase) { nivose_boxes(agent, 0.0, false); }
unsafe extern "C" fn game_nivose_h(agent: &mut L2CAgentBase) { nivose_boxes(agent, 0.0, true); }
unsafe extern "C" fn game_air_nivose(agent: &mut L2CAgentBase) { nivose_boxes(agent, 4.0, false); }
unsafe extern "C" fn game_air_nivose_h(agent: &mut L2CAgentBase) { nivose_boxes(agent, 4.0, true); }

/// green flames DROPPED where the bones are (they stay where lit): a ground burst at take-off, a crescent along the
/// kicking feet (left f11-19, right f15-21), a column off feet / knees every 2 f + small hip flames. Each burns out
/// as the next is lit (rate tap 1.6 / held 1.3 - the held version rises faster)
unsafe fn nivose_fx(agent: &mut L2CAgentBase, off: f32, high: bool) {
    let rate = if high { 1.3 } else { 1.6 };
    let col_end = if high { 24 } else { 26 };
    let mut ev: Vec<(f32, &str, f32)> = vec![(10.0, "top", 1.2)];
    ev.extend((11..=19).map(|k| (k as f32, "footl", 0.8)));
    ev.extend((15..=21).map(|k| (k as f32, "footr", 0.75)));
    let col = ["footl", "kneer", "footr", "kneel"];
    ev.extend((10..=col_end).step_by(2).enumerate().map(|(n, k)| (k as f32 + 0.5, col[n % 4], 0.8)));
    ev.extend((12..=col_end).step_by(4).map(|k| (k as f32 + 0.25, "hip", 0.55)));
    ev.push((11.0, "impact", 0.8));
    ev.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (f, bone, size) in ev {
        match bone {
            "impact" => fx_impact(agent, f - off, 13.5, 13.0, size),
            "top" => fire_drop(agent, (f - off).max(1.0), bone, 0.0, size, 1.0),
            _ => fire_drop(agent, (f - off).max(1.0), bone, 0.0, size, rate),
        }
    }
}
unsafe extern "C" fn effect_nivose(agent: &mut L2CAgentBase) { nivose_fx(agent, 0.0, false); }
unsafe extern "C" fn effect_nivose_h(agent: &mut L2CAgentBase) { nivose_fx(agent, 0.0, true); }
unsafe extern "C" fn effect_air_nivose(agent: &mut L2CAgentBase) { nivose_fx(agent, 4.0, false); }
unsafe extern "C" fn effect_air_nivose_h(agent: &mut L2CAgentBase) { nivose_fx(agent, 4.0, true); }
/// voice: "Nivose" (vc_dolly_special_h01; the held one = his EX call, h02) at the start, then the swing
unsafe fn nivose_sound(agent: &mut L2CAgentBase, off: f32, vc: &str) {
    se(agent, 6.0 - off, vc);
    se(agent, 10.0 - off, "se_dolly_swing_l");
}
unsafe extern "C" fn sound_nivose(agent: &mut L2CAgentBase) { nivose_sound(agent, 0.0, "vc_dolly_special_h01"); }
unsafe extern "C" fn sound_nivose_h(agent: &mut L2CAgentBase) { nivose_sound(agent, 0.0, "vc_dolly_special_h02"); }
unsafe extern "C" fn sound_air_nivose(agent: &mut L2CAgentBase) { nivose_sound(agent, 4.0, "vc_dolly_special_h01"); }
unsafe extern "C" fn sound_air_nivose_h(agent: &mut L2CAgentBase) { nivose_sound(agent, 4.0, "vc_dolly_special_h02"); }
unsafe extern "C" fn expression_nivose(agent: &mut L2CAgentBase) { expr(agent, 11.0, true); }
unsafe extern "C" fn expression_air_nivose(agent: &mut L2CAgentBase) { expr(agent, 7.0, true); }

/// every frame: the ground, a ledge or a hit frees the lock
pub unsafe fn frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if air_refreshed(boma) || hurt(StatusModule::status_kind(boma)) {
        NV_LOCK[entry(boma)] = false;
    }
}

pub fn install(agent: &mut Agent) {
    install_status(agent, &[*FIGHTER_STATUS_KIND_SPECIAL_HI, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_HI_COMMAND],
                   nivose_pre, nivose_main, status_none);
    for (name, game, effect, sound, expression) in [
        ("specialhinivose", game_nivose as AcmdFunction, effect_nivose as AcmdFunction, sound_nivose as AcmdFunction,
         expression_nivose as AcmdFunction),
        ("specialhinivoseh", game_nivose_h, effect_nivose_h, sound_nivose_h, expression_nivose),
        ("specialairhinivose", game_air_nivose, effect_air_nivose, sound_air_nivose, expression_air_nivose),
        ("specialairhinivoseh", game_air_nivose_h, effect_air_nivose_h, sound_air_nivose_h, expression_air_nivose),
    ] {
        install_acmd(agent, name, game, effect, sound, expression);
    }
}
