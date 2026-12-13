//! Normal cancels and chains, run every frame (lib.rs frame):
//! - jab 1 / jab 2 cancel into the side tilt on contact (hit or shield, after the hitlag);
//! - a side-tilt input with the stick down becomes the crouching attack (no side tilt while crouching);
//! - BACK TILT: a side tilt input backward plays Floreal moving back (attack_s3_b) and keeps his facing; no walking
//!   turn-around while it is spammed (stick held back, or within BT_GRACE frames of the last one) - a turn dash still
//!   goes through;
//! - D-TILT CHAIN: on contact a down + A input plays the chained d-tilt attack_lw3_2 (its own motion: his crouching
//!   LK; no pull-in; two in a row, no third), a side-tilt input cancels it
//!   into the f-tilt / back tilt; specials come from its scripts' special cancel (both d-tilts);
//! - d-air: on hit it cancels into f-air, u-air or a special (the chained aerial = FROM_DAIR: the u-air never spikes,
//!   the f-air reaches low in front - normals.rs);
//! - up tilt: on contact it cancels into a special.
//! Back-tilt decisions key on the MOTION (whatever status plays it) and on LAST_LR = his facing from before the input
//! (frozen during tilts and turns, so a backward input the game turned him for is still seen as backward).
//! Contact is LATCHED per motion: the moves' clear_all resets is_infliction a few frames after the hit.
use smash::{app::lua_bind::*, hash40, lib::lua_const::*, lua2cpp::*, phx::Hash40};
use crate::common::*;

static mut LAST_LR: [f32; ENTRIES] = [1.0; ENTRIES];
/// the tilt motion whose first frame was handled (decisions are made once per move)
static mut DONE_MOTION: [u64; ENTRIES] = [0; ENTRIES];
/// motion frame of the last callback: a tilt that restarts with the same motion is a new move
static mut PREV_FRAME: [f32; ENTRIES] = [0.0; ENTRIES];
static mut CONTACT: [bool; ENTRIES] = [false; ENTRIES];
static mut CONTACT_MOTION: [u64; ENTRIES] = [0; ENTRIES];
/// jab 1 made contact (kept through jab 2)
static mut JAB_HIT: [bool; ENTRIES] = [false; ENTRIES];
static mut BT_TIMER: [i32; ENTRIES] = [0; ENTRIES];
static mut BT_LR: [f32; ENTRIES] = [1.0; ENTRIES];
/// d-tilts in the current string (1 = the first, 2 = chained once) and last frame's status (a new d-tilt = entered)
static mut LW3_COUNT: [u8; ENTRIES] = [0; ENTRIES];
static mut PREV_STATUS: [i32; ENTRIES] = [-1; ENTRIES];
/// the chained d-tilt's OWN contact (the status-wide infliction flag still holds the first one's hit)
static mut LW3_HIT2: [bool; ENTRIES] = [false; ENTRIES];
/// the running aerial came from the d-air chain (read by the u-air / f-air scripts)
static mut FROM_DAIR: [bool; ENTRIES] = [false; ENTRIES];
const LW3_MAX: u8 = 2;
const CHAIN_BLEND: f32 = 3.0;
const BT_GRACE: i32 = 15;
/// stick: x below -STICK_X = back, y below -DOWN_STICK = down, |x| > STICK_X and |y| < STICK_Y = sideways
const DOWN_STICK: f32 = 0.4;

/// undo the game's turn for a backward tilt (facing + the motion energy's direction)
unsafe fn face_back(boma: Boma) {
    turn_around(boma);
    set_motion_dir(boma);
}

unsafe fn play(boma: Boma, motion: &str, blend: f32) {
    MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, blend, false, false);
}

/// start a tilt motion as a fresh move (decided, frame counter reset)
unsafe fn start(e: usize, boma: Boma, motion: &str, blend: f32) {
    DONE_MOTION[e] = hash40(motion);
    PREV_FRAME[e] = 0.0;
    play(boma, motion, blend);
}

pub unsafe fn frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let status = StatusModule::status_kind(boma);
    let motion = MotionModule::motion_kind(boma);
    let lr = PostureModule::lr(boma);
    let (sx, sy) = stick(boma);
    let cat = ControlModule::get_command_flag_cat(boma, 0);
    let stop = StopModule::is_stop(boma);
    let frame = MotionModule::frame(boma);
    let is = |name: &str| motion == hash40(name);

    if motion != CONTACT_MOTION[e] {
        CONTACT_MOTION[e] = motion;
        CONTACT[e] = false;
    }
    CONTACT[e] |= contact(boma);
    let first = DONE_MOTION[e] != motion || frame < PREV_FRAME[e];
    PREV_FRAME[e] = frame;
    let tilt = is("attack_s3_s") || is("attack_s3_b");
    if !tilt {
        DONE_MOTION[e] = 0;
    }

    // never a jab 3 (Terry's): jab 2's script shuts the combo window, and if the game still starts attack_13 he
    // drops out of it the next frame (this runs from the main loop, never in the frame a status starts)
    if is("attack_13") && frame >= 1.0 {
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        return;
    }
    // jab -> side tilt. While the stick is sideways jab 1's combo window stays shut (A = the tilt, not the knee)
    if is("attack_11") || is("attack_12") {
        if is("attack_11") {
            if frame < 1.0 {
                JAB_HIT[e] = false;
            }
            JAB_HIT[e] |= CONTACT[e];
            if frame >= 7.0 {
                let side = sx.abs() > STICK_X && sy.abs() < STICK_Y;
                for f in [*FIGHTER_STATUS_ATTACK_FLAG_ENABLE_COMBO, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_NO_HIT_COMBO] {
                    if side { WorkModule::off_flag(boma, f) } else { WorkModule::on_flag(boma, f) }
                }
            }
        }
        if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 && (JAB_HIT[e] || CONTACT[e]) && !stop {
            fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_S3.into(), true.into());
        }
    } else if status != *FIGHTER_STATUS_KIND_ATTACK {
        JAB_HIT[e] = false;
    }

    // side tilt input: the stick DOWN = the crouching attack, back = the back tilt
    if is("attack_s3_s") && first {
        DONE_MOTION[e] = motion;
        if sy < -DOWN_STICK {
            fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_LW3.into(), true.into());
            return;
        }
        let turned = lr != LAST_LR[e];
        if turned {
            face_back(boma);
        }
        if turned || sx < -STICK_X {
            start(e, boma, "attack_s3_b", 0.0);
            BT_TIMER[e] = BT_GRACE;
            BT_LR[e] = PostureModule::lr(boma);
        }
    }

    // d-tilt chain: once more on a down + A input, into the side tilts on a side-tilt input (all on contact)
    if status == *FIGHTER_STATUS_KIND_ATTACK_LW3 {
        if PREV_STATUS[e] != status {
            LW3_COUNT[e] = 1;
        }
        LW3_HIT2[e] |= AttackModule::is_infliction(boma, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD);
        let hit = if LW3_COUNT[e] > 1 { LW3_HIT2[e] } else { CONTACT[e] };
        if hit && !stop {
            if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3 != 0 && LW3_COUNT[e] < LW3_MAX {
                LW3_COUNT[e] += 1;
                LW3_HIT2[e] = false;
                AttackModule::clear_all(boma);
                play(boma, "attack_lw3_2", CHAIN_BLEND);
            } else if cat & *FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3 != 0 && sy > -DOWN_STICK {
                fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_S3.into(), true.into());
            }
        }
    }
    PREV_STATUS[e] = status;

    // no walking turn-around while the back tilt is spammed (a turn dash goes through)
    if BT_TIMER[e] > 0 {
        let held = ControlModule::get_stick_x(boma) * BT_LR[e] < -STICK_X;
        BT_TIMER[e] = if is("attack_s3_b") || held { BT_GRACE } else { BT_TIMER[e] - 1 };
        if StatusModule::situation_kind(boma) != *SITUATION_KIND_GROUND || status == *FIGHTER_STATUS_KIND_TURN_DASH {
            BT_TIMER[e] = 0;
        } else if status == *FIGHTER_STATUS_KIND_TURN {
            if PostureModule::lr(boma) != BT_LR[e] {
                face_back(boma);
            }
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        }
    }

    if status != *FIGHTER_STATUS_KIND_ATTACK_AIR || !(is("attack_air_lw") || is("attack_air_hi") || is("attack_air_f")) {
        FROM_DAIR[e] = false;
    }
    if status == *FIGHTER_STATUS_KIND_ATTACK_AIR && is("attack_air_lw") && CONTACT[e] && !stop {
        dair_cancel(fighter, cat);
    }
    // up tilt -> any special once it has connected (Terry's up tilt status doesn't take the hit-cancel flag the other
    // normals use)
    if status == *FIGHTER_STATUS_KIND_ATTACK_HI3 && CONTACT[e] && !stop {
        special_into(fighter, cat);
    }

    if !tilt && ![*FIGHTER_STATUS_KIND_TURN, *FIGHTER_STATUS_KIND_TURN_DASH, *FIGHTER_STATUS_KIND_TURN_RUN]
        .contains(&status)
    {
        LAST_LR[e] = PostureModule::lr(boma);
    }
}

/// a special input -> that special, if it may start now (true if one started)
unsafe fn special_into(fighter: &mut L2CFighterCommon, cat: i32) -> bool {
    for (flag, kind) in [(*FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_HI, *FIGHTER_STATUS_KIND_SPECIAL_HI),
                         (*FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_LW, *FIGHTER_STATUS_KIND_SPECIAL_LW),
                         (*FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_S, *FIGHTER_STATUS_KIND_SPECIAL_S),
                         (*FIGHTER_PAD_CMD_CAT1_FLAG_SPECIAL_N, *FIGHTER_STATUS_KIND_SPECIAL_N)] {
        if cat & flag != 0 && crate::gates::special_allowed(fighter.module_accessor, kind) {
            fighter.change_status(kind.into(), true.into());
            return true;
        }
    }
    false
}

/// d-air hit -> a special, the f-air or the u-air (the chained u-air never spikes)
unsafe fn dair_cancel(fighter: &mut L2CFighterCommon, cat: i32) {
    if special_into(fighter, cat) {
        return;
    }
    let boma = fighter.module_accessor;
    if let Some(kind) = aerial_input(boma, cat)
        .filter(|&k| k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_F || k == *FIGHTER_COMMAND_ATTACK_AIR_KIND_HI)
    {
        ControlModule::set_attack_air_kind(boma, kind);
        FROM_DAIR[entry(boma)] = true;
        fighter.change_status(FIGHTER_STATUS_KIND_ATTACK_AIR.into(), true.into());
    }
}

/// the running u-air / f-air came out of the d-air chain
pub unsafe fn from_dair(boma: Boma) -> bool {
    FROM_DAIR[entry(boma)]
}
