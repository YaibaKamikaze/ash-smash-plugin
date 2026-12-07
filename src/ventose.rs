//! NEUTRAL-B = VENTOSE: Ash's own status in place of Terry's Power Wave, and its projectile.
//! - ground VENTOSE_00 (shot f18); B still held at f14 -> VENTOSE_01 (2nd swipe = 2nd shot f42);
//! - air = KOF jumping blowback (shot f14); the first one per airtime stalls him and pops him up AT the shot;
//! - projectile = Smashline clone of Mario's fireball as dolly "ventose", drawn by its own CRESCENT model.
//!   It pops in, flickers like a flame, streams a green ribbon behind it, and at the
//!   end of its life / on the ground dissolves (no hitbox, slowing, shrinking) with a green burst; on hit / shield
//!   it bursts and is gone.
use smash::{app::{lua_bind::*, GroundCliffCheckKind, GroundCorrectKind, SituationKind}, lib::{lua_const::*, L2CValue},
            lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};

use crate::common::*;

/// the clone's article id (set in install_weapon, before the agents are installed)
static mut VENTOSE_ID: i32 = -1;

static mut V_AIR: [bool; ENTRIES] = [false; ENTRIES];
static mut V_HIGH: [bool; ENTRIES] = [false; ENTRIES];
static mut V_DECIDED: [bool; ENTRIES] = [false; ENTRIES];
static mut V_SHOTS: [usize; ENTRIES] = [0; ENTRIES];
/// the air stall was used this airtime / is armed for this move / already applied
static mut V_AIR_USED: [bool; ENTRIES] = [false; ENTRIES];
static mut V_POP: [bool; ENTRIES] = [false; ENTRIES];
static mut V_STALLED: [bool; ENTRIES] = [false; ENTRIES];
/// the shot being spawned: (air, index, high version) - read by the projectile's main
static mut SHOT: [(bool, usize, bool); ENTRIES] = [(false, 0, false); ENTRIES];

const DECIDE: f32 = 14.0;
const SHOTS_GROUND: &[f32] = &[18.0];
const SHOTS_HIGH: &[f32] = &[18.0, 42.0];
const SHOTS_AIR: &[f32] = &[14.0];
/// air stall: one small hop up (gravity-energy speed) and a slow fall while the move plays
const AIR_RISE: f32 = 0.9;
const AIR_FALL_MAX: f32 = 0.7;
const AIR_X_KEEP: f32 = 0.4;

// ================================================================ the fighter's SPECIAL_N
unsafe extern "C" fn ventose_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    own_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_N, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_N)
}

unsafe extern "C" fn ventose_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    V_AIR[e] = in_air(boma);
    V_HIGH[e] = false;
    V_DECIDED[e] = V_AIR[e];   // the air version is always the single shot
    V_SHOTS[e] = 0;
    V_POP[e] = false;
    V_STALLED[e] = false;
    if V_AIR[e] {
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_FALL);
        if !V_AIR_USED[e] {
            V_AIR_USED[e] = true;
            V_POP[e] = true;
        }
        MotionModule::change_motion(boma, Hash40::new("special_air_n"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        MotionModule::change_motion(boma, Hash40::new("special_n"), 0.0, 1.0, false, 0.0, false, false);
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(ventose_loop as *const () as _))
}

unsafe extern "C" fn ventose_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if V_AIR[e] != in_air(boma) {
        let st = if V_AIR[e] { FIGHTER_STATUS_KIND_LANDING } else { FIGHTER_STATUS_KIND_FALL };
        fighter.change_status(st.into(), false.into());
        return 1.into();
    }
    let frame = MotionModule::frame(boma);
    // the air stall (from f1: in main the FALL kinetic's start-up would overwrite the speeds)
    if V_POP[e] && !V_STALLED[e] && frame >= 1.0 {
        V_STALLED[e] = true;
        let vx = KineticModule::get_sum_speed_x(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, vx * AIR_X_KEEP, 0.0);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        sv_kinetic_energy!(set_limit_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, AIR_FALL_MAX);
    }
    // hold B = the high version (both motions match until f26)
    if !V_DECIDED[e] && frame >= DECIDE {
        V_DECIDED[e] = true;
        if special_held(boma) {
            V_HIGH[e] = true;
            MotionModule::change_motion_inherit_frame(boma, Hash40::new("special_n_high"), -1.0, 1.0, 0.0, false, false);
        }
    }
    let shots = if V_AIR[e] { SHOTS_AIR } else if V_HIGH[e] { SHOTS_HIGH } else { SHOTS_GROUND };
    if let Some(&f) = shots.get(V_SHOTS[e]) {
        if frame >= f && VENTOSE_ID >= 0 {
            SHOT[e] = (V_AIR[e], V_SHOTS[e], V_HIGH[e]);
            V_SHOTS[e] += 1;
            ArticleModule::generate_article(boma, VENTOSE_ID, false, -1);
            if V_POP[e] {
                V_POP[e] = false;
                sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, AIR_RISE);
            }
        }
    }
    if MotionModule::is_end(boma) {
        let st = if V_AIR[e] { FIGHTER_STATUS_KIND_FALL } else { FIGHTER_STATUS_KIND_WAIT };
        fighter.change_status(st.into(), false.into());
        return 1.into();
    }
    0.into()
}

/// the air stall comes back on landing or a ledge grab
unsafe extern "C" fn ventose_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let st = StatusModule::status_kind(boma);
    if !in_air(boma) || st == *FIGHTER_STATUS_KIND_CLIFF_CATCH || st == *FIGHTER_STATUS_KIND_CLIFF_WAIT {
        V_AIR_USED[entry(boma)] = false;
    }
}

// ================================================================ the projectile (dolly_ventose)
const W_SLOTS: usize = 64;
static mut W: Slots<W_SLOTS> = Slots([0; W_SLOTS]);
static mut W_VEL: [(f32, f32); W_SLOTS] = [(0.0, 0.0); W_SLOTS];
/// flight angle (deg, + = up): the crescent and its hitbox / ribbon are tilted with it
static mut W_ANG: [f32; W_SLOTS] = [0.0; W_SLOTS];
static mut W_LIFE: [i32; W_SLOTS] = [0; W_SLOTS];
/// frames left of the dissolve (0 = flying)
static mut W_DYING: [i32; W_SLOTS] = [0; W_SLOTS];
/// (damage, kbg, bkb) - read by game_regular
static mut W_HIT: [(f32, i32, i32); W_SLOTS] = [(0.0, 0, 0); W_SLOTS];

const SPEED: f32 = 1.6;
const LIFE: i32 = 50;
const DIE: i32 = 12;
/// spawn point from Ash (y up, z forward), just ahead of the swiping hand. The ground crescent flies at y 13 (its
/// 11-unit height then reaches down to short fighters)
const SPAWN_GROUND: (f32, f32) = (13.0, 9.0);
const SPAWN_AIR: (f32, f32) = (15.0, 9.0);
/// the air shot flies angled down (like Terry's air Power Wave); the crescent model is built at this angle
const AIR_ANGLE: f32 = -30.0;
/// hitbox = a capsule through the crescent's back, tip to tip
const HIT_HALF: f32 = 4.2;
const HIT_Z: f32 = -1.5;
const HIT_SIZE: f32 = 3.8;
/// ribbon trail behind it: a vertical segment the crescent's height, so it sweeps the plane it flies in (faces the
/// camera)
const RIBBON_HALF: f32 = 4.5;
const RIBBON_Z: f32 = -1.0;
const RIBBON_LEN: u64 = 8;

/// a point (y, z) of the straight crescent, pitched like the shot
fn pitched(y: f32, z: f32, ang: f32) -> (f32, f32) {
    let (s, c) = ang.to_radians().sin_cos();
    (z * s + y * c, z * c - y * s)
}

unsafe extern "C" fn w_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(weapon.module_accessor, SituationKind(*SITUATION_KIND_AIR), *WEAPON_KINETIC_TYPE_NONE,
                                *GROUND_CORRECT_KIND_AIR as u32, GroundCliffCheckKind(0), false, 0, 0, 0, 0);
    0.into()
}

unsafe extern "C" fn w_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w = weapon.module_accessor;
    let k = W.claim(w);
    let owner = owner_of(w);
    let (air, idx, high) = SHOT[entry(owner)];
    let lr = PostureModule::lr(owner);
    let op = *PostureModule::pos(owner);
    let (sy, sz) = if air { SPAWN_AIR } else { SPAWN_GROUND };
    PostureModule::set_pos(w, &Vector3f { x: op.x + lr * sz, y: op.y + sy, z: op.z });
    PostureModule::set_lr(w, lr);
    PostureModule::update_rot_y_lr(w);
    ModelModule::set_mesh_visibility(w, Hash40::new("crescent"), !air);
    ModelModule::set_mesh_visibility(w, Hash40::new("crescent_down"), air);
    let ang = if air { AIR_ANGLE } else { 0.0 };
    W_ANG[k] = ang;
    W_VEL[k] = (SPEED * ang.to_radians().cos() * lr, SPEED * ang.to_radians().sin());
    W_LIFE[k] = LIFE;
    W_DYING[k] = 0;
    W_HIT[k] = if !high { (7.0, 50, 40) } else if idx == 0 { (5.0, 40, 30) } else { (6.0, 55, 45) };
    MotionModule::change_motion(w, Hash40::new("regular"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(w_loop as *const () as _))
}

unsafe fn w_remove(weapon: &mut L2CWeaponCommon, k: usize) -> L2CValue {
    W.free(k);
    remove_weapon(weapon);
    1.into()
}

unsafe extern "C" fn w_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w = weapon.module_accessor;
    let k = W.find(w);
    let p = *PostureModule::pos(w);
    PostureModule::set_pos(w, &Vector3f { x: p.x + W_VEL[k].0, y: p.y + W_VEL[k].1, z: p.z });
    W_LIFE[k] -= 1;
    // pops in over 5 f, then flickers like a flame (two overlapping sines on its size)
    let age = (LIFE - W_LIFE[k]) as f32;
    let flicker = 1.0 + 0.10 * (age * 0.9).sin() + 0.05 * (age * 2.3).sin();
    if W_DYING[k] > 0 {
        W_DYING[k] -= 1;
        W_VEL[k].0 *= 0.8;
        W_VEL[k].1 *= 0.8;
        ModelModule::set_scale(w, W_DYING[k] as f32 / DIE as f32 * flicker);
        return if W_DYING[k] == 0 { w_remove(weapon, k) } else { 0.into() };
    }
    ModelModule::set_scale(w, (0.6 + 0.4 * (age / 5.0).min(1.0)) * flicker);
    let hit = contact(w);
    let ground = GroundModule::is_touch(w, *GROUND_TOUCH_FLAG_ALL as u32);
    if W_LIFE[k] <= 0 || hit || ground {
        burst(w, p, 0.8);
        if hit {
            return w_remove(weapon, k);
        }
        AttackModule::clear_all(w);
        if ground {
            W_VEL[k] = (0.0, 0.0);
        }
        W_DYING[k] = DIE;
    }
    0.into()
}

unsafe extern "C" fn w_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn game_regular(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        let k = W.find(agent.module_accessor);
        let (dmg, kbg, bkb) = W_HIT[k];
        let (y0, z0) = pitched(-HIT_HALF, HIT_Z, W_ANG[k]);
        let (y1, z1) = pitched(HIT_HALF, HIT_Z, W_ANG[k]);
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), dmg, 45, kbg, 0, bkb, HIT_SIZE, 0.0, y0, z0, Some(0.0),
                       Some(y1), Some(z1), 1.0, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0,
                       true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL,
                       *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_M,
                       *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_ENERGY);
        AttackModule::enable_safe_pos(agent.module_accessor);
    }
}

/// the green ribbon (Ash's trail texture) from f2, faded out over 5 f when the dissolve starts
unsafe extern "C" fn effect_regular(agent: &mut L2CAgentBase) {
    at(agent, 2.0);
    if macros::is_excute(agent) {
        let ang = W_ANG[W.find(agent.module_accessor)];
        let (y0, z0) = pitched(-RIBBON_HALF, RIBBON_Z, ang);
        let (y1, z1) = pitched(RIBBON_HALF, RIBBON_Z, ang);
        trail_seg(agent, "top", (0.0, y0, z0), (0.0, y1, z1), RIBBON_LEN);
    }
    for _ in 0..LIFE + DIE {
        smash::app::sv_animcmd::wait(agent.lua_state_agent, 1.0);
        if macros::is_excute(agent) && W_DYING[W.find(agent.module_accessor)] > 0 {
            macros::AFTER_IMAGE_OFF(agent, 5);
            break;
        }
    }
}

// ---------------------------------------------------------------- Ash's swipe
/// green fire on the swiping hand + the arm trail
unsafe fn swipe_fx(agent: &mut L2CAgentBase, f: f32) {
    trail(agent, f - 1.0, "arml", 5, false);
    fire_on(agent, f, "handl", 0.0, 0.0, 0.9);
    trail_off(agent, f + 4.0);
}
unsafe extern "C" fn effect_specialn(agent: &mut L2CAgentBase) { swipe_fx(agent, 16.0); }
unsafe extern "C" fn effect_specialnhigh(agent: &mut L2CAgentBase) {
    swipe_fx(agent, 16.0);
    swipe_fx(agent, 40.0);
}
unsafe extern "C" fn effect_specialairn(agent: &mut L2CAgentBase) { swipe_fx(agent, 13.0); }
// voices = his KOF calls (vc_dolly_special_n01 = "Ventose", n02 = the EX one)
unsafe extern "C" fn sound_specialn(agent: &mut L2CAgentBase) {
    se(agent, 3.0, "vc_dolly_special_n01");
    se(agent, 16.0, "se_dolly_swing_l");
}
unsafe extern "C" fn sound_specialnhigh(agent: &mut L2CAgentBase) {
    se(agent, 3.0, "vc_dolly_special_n02");
    se(agent, 16.0, "se_dolly_swing_l");
    se(agent, 40.0, "se_dolly_swing_l");
}
unsafe extern "C" fn sound_specialairn(agent: &mut L2CAgentBase) {
    se(agent, 2.0, "vc_dolly_special_n01");
    se(agent, 13.0, "se_dolly_swing_l");
}

/// clone the projectile (must run before any agent is installed)
pub fn install_weapon() {
    let c = smashline::clone_weapon("dolly", "ventose", *WEAPON_KIND_MARIO_FIREBALL, false);
    unsafe {
        VENTOSE_ID = c.generate_id;
    }
    Agent::new("dolly_ventose")
        .status(Pre, 0, w_pre)
        .status(Main, 0, w_main)
        .status(End, 0, w_end)
        .acmd("game_regular", game_regular, Low)
        .acmd("effect_regular", effect_regular, Low)
        .acmd("sound_regular", no_script, Low)
        .install();
}

pub fn install(agent: &mut Agent) {
    install_status(agent, &[*FIGHTER_STATUS_KIND_SPECIAL_N], ventose_pre, ventose_main, status_none);
    agent.on_line(Main, ventose_frame);
    install_acmd(agent, "specialn", no_script, effect_specialn, sound_specialn, no_script);
    install_acmd(agent, "specialnhigh", no_script, effect_specialnhigh, sound_specialnhigh, no_script);
    install_acmd(agent, "specialairn", no_script, effect_specialairn, sound_specialairn, no_script);
}
