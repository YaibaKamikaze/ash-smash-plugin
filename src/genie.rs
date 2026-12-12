//! DOWN-B = GENIE (ground): Ash's own status in place of Terry's Power Dunk (SPECIAL_LW + his command-input version);
//! in the air the same status runs the DIVE (dive.rs).
//! A direction held right after the input picks where the orb goes; it acts like a mine: it explodes after a bit,
//! or when an opponent touches it.
//! - GENIE_00: the left hand rises, then pushes forward-down = the orb is SENT at f16. B still held at f8 = GENIE_01
//!   (the hand kept up longer = charged): sent at f31, a stronger, bigger blast. Both play at RATE (slower than KOF).
//! - AIM: the last direction held between the input and the send picks where the orb goes (relative to Ash, y up,
//!   z forward): none = in front, forward = far, back = close, up = high, down = low and close. The HELD version
//!   has its own, steeper / longer set: none = up-forward diagonal, forward = far and up, back = just above in front,
//!   up = nearly straight up, down = far along the ground.
//! - the ORB (a Smashline clone of Mario's fireball as dolly "genie", with its own model: a glowing orb, radius 2.5,
//!   dark version for c59 / c63; small flames licking up round it) glides from his hand to that spot (harmless on
//!   the way), then hovers there as a MINE: touching it (hit or shield) sets it off, and its fuse runs out after FUSE
//!   frames. The blast = the touch hitbox swelling to the blast size (HIT_TAP / HIT_HIGH) for BLAST frames (same
//!   id = whoever touched it isn't hit twice). One orb per player: a new Genie sets the old one off.
//! - the orb fizzles out (no blast) when Ash is hit, grabbed or KO'd.
//! The orb outlives its 100-frame motion, so its hitboxes / effects run from its status code, not its scripts.
use smash::{app::{lua_bind::*, GroundCliffCheckKind, GroundCorrectKind, SituationKind}, lib::{lua_const::*, L2CValue},
            lua2cpp::*, phx::*};
use smash_script::*;
use smashline::{Priority::*, *};

use crate::common::*;

static mut GENIE_ID: i32 = -1;

static mut GN_HIGH: [bool; ENTRIES] = [false; ENTRIES];
static mut GN_DECIDED: [bool; ENTRIES] = [false; ENTRIES];
static mut GN_SENT: [bool; ENTRIES] = [false; ENTRIES];
static mut GN_AIM: [usize; ENTRIES] = [AIM_NONE; ENTRIES];
/// the orb being sent: (world target, high version) - read by the orb's main
static mut SHOT: [((f32, f32), bool); ENTRIES] = [((0.0, 0.0), false); ENTRIES];
/// each player's live orb (its slot)
static mut OWN: [Option<usize>; ENTRIES] = [None; ENTRIES];

const DECIDE: f32 = 8.0;
const SEND: f32 = 16.0;
const SEND_HIGH: f32 = 31.0;
/// Ash's summon plays slower than KOF's (more start-up / end lag, the orb easier to see coming)
const RATE: f32 = 0.85;
/// aim directions (index into AIMS)
const AIM_NONE: usize = 0;
const AIM_FAR: usize = 1;
const AIM_NEAR: usize = 2;
const AIM_UP: usize = 3;
const AIM_DOWN: usize = 4;
/// aim targets (z forward, y up) from Ash's position: [tap, held][none, far, near, up, down]
const AIMS: [[(f32, f32); 5]; 2] = [
    [(22.0, 4.0), (38.0, 4.0), (9.0, 4.0), (20.0, 22.0), (12.0, 2.8)],
    [(28.0, 12.0), (46.0, 9.0), (7.0, 18.0), (10.0, 34.0), (32.0, 2.8)],
];
const AIM_STICK: f32 = 0.5;

// ================================================================ the fighter's SPECIAL_LW
unsafe extern "C" fn genie_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    own_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_LW, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_LW)
}

/// leaving down-B any way: normal air limits again (the dive changes them)
unsafe extern "C" fn down_b_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    if in_air(fighter.module_accessor) {
        restore_air_limits(fighter);
    }
    0.into()
}

/// down-B: Genie on the ground, the dive in the air
unsafe extern "C" fn down_b_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if in_air(fighter.module_accessor) { crate::dive::main(fighter) } else { genie_main(fighter) }
}

unsafe fn genie_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    GN_HIGH[e] = false;
    GN_DECIDED[e] = false;
    GN_SENT[e] = false;
    GN_AIM[e] = AIM_NONE;
    GroundModule::correct(boma, GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    MotionModule::change_motion(boma, Hash40::new("special_lw_genie"), 0.0, RATE, false, 0.0, false, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(genie_loop as *const () as _))
}

unsafe extern "C" fn genie_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    if in_air(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        return 1.into();
    }
    let frame = MotionModule::frame(boma);
    if !GN_DECIDED[e] && frame >= DECIDE {
        GN_DECIDED[e] = true;
        if special_held(boma) {
            GN_HIGH[e] = true;
            MotionModule::change_motion_inherit_frame(boma, Hash40::new("special_lw_genie_h"), -1.0, RATE, 0.0, false,
                                                      false);
        }
    }
    if !GN_SENT[e] {
        let (sx, sy) = stick(boma);
        if sy > AIM_STICK {
            GN_AIM[e] = AIM_UP;
        } else if sy < -AIM_STICK {
            GN_AIM[e] = AIM_DOWN;
        } else if sx > AIM_STICK {
            GN_AIM[e] = AIM_FAR;
        } else if sx < -AIM_STICK {
            GN_AIM[e] = AIM_NEAR;
        }
        if frame >= if GN_HIGH[e] { SEND_HIGH } else { SEND } && GENIE_ID >= 0 {
            GN_SENT[e] = true;
            if let Some(k) = OWN[e] {
                W_DETONATE[k] = true;
            }
            let lr = PostureModule::lr(boma);
            let p = *PostureModule::pos(boma);
            let (z, y) = AIMS[GN_HIGH[e] as usize][GN_AIM[e]];
            SHOT[e] = ((p.x + lr * z, p.y + y), GN_HIGH[e]);
            ArticleModule::generate_article(boma, GENIE_ID, false, -1);
        }
    }
    if MotionModule::is_end(boma) {
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        return 1.into();
    }
    0.into()
}

// ---------------------------------------------------------------- Ash's scripts
/// green fire gathering on the raised hand, a swipe as the orb is sent
unsafe fn summon_fx(agent: &mut L2CAgentBase, send: f32, high: bool) {
    fire_on(agent, 4.0, "handl", 0.0, 0.0, 0.6);
    if high {
        fire_on(agent, 16.0, "handl", 0.0, 0.0, 0.8);
    }
    trail(agent, send - 2.0, "arml", 4, false);
    fire_on(agent, send - 1.0, "handl", 0.0, 0.0, if high { 1.1 } else { 0.9 });
    trail_off(agent, send + 3.0);
}
unsafe extern "C" fn effect_genie(agent: &mut L2CAgentBase) { summon_fx(agent, SEND, false); }
unsafe extern "C" fn effect_genie_h(agent: &mut L2CAgentBase) { summon_fx(agent, SEND_HIGH, true); }
/// voice: "Genie" (vc_dolly_special_l01) as the orb is sent
unsafe extern "C" fn sound_genie(agent: &mut L2CAgentBase) {
    se(agent, SEND - 4.0, "vc_dolly_special_l01");
    se(agent, SEND - 2.0, "se_dolly_swing_m");
}
unsafe extern "C" fn sound_genie_h(agent: &mut L2CAgentBase) {
    se(agent, SEND_HIGH - 4.0, "vc_dolly_special_l01");
    se(agent, SEND_HIGH - 2.0, "se_dolly_swing_l");
}
unsafe extern "C" fn expression_genie(agent: &mut L2CAgentBase) { expr(agent, SEND, false); }
unsafe extern "C" fn expression_genie_h(agent: &mut L2CAgentBase) { expr(agent, SEND_HIGH, true); }

/// the orb fizzles out when its owner is hit, grabbed or KO'd
pub unsafe fn frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let e = entry(boma);
    let Some(k) = OWN[e] else { return };
    let st = StatusModule::status_kind(boma);
    if hurt(st) {
        W_FIZZLE[k] = true;
    }
}

// ================================================================ the orb (dolly_genie)
const W_SLOTS: usize = 16;
static mut W: Slots<W_SLOTS> = Slots([0; W_SLOTS]);
static mut W_OWNER: [usize; W_SLOTS] = [0; W_SLOTS];
static mut W_FROM: [(f32, f32); W_SLOTS] = [(0.0, 0.0); W_SLOTS];
static mut W_TO: [(f32, f32); W_SLOTS] = [(0.0, 0.0); W_SLOTS];
static mut W_HIGH: [bool; W_SLOTS] = [false; W_SLOTS];
static mut W_AGE: [i32; W_SLOTS] = [0; W_SLOTS];
/// frames left of the blast (0 = not blasting)
static mut W_BLAST: [i32; W_SLOTS] = [0; W_SLOTS];
/// set off by its owner's next Genie
static mut W_DETONATE: [bool; W_SLOTS] = [false; W_SLOTS];
/// its owner was hit: fizzle out (frames left of the fade, 0 = not fading)
static mut W_FIZZLE: [bool; W_SLOTS] = [false; W_SLOTS];
static mut W_FADE: [i32; W_SLOTS] = [0; W_SLOTS];

/// spawn point from Ash: his hand as it pushes forward
const SPAWN: (f32, f32) = (6.0, 14.0);
/// frames to glide to its spot; it is harmless until it gets there (a mine, never a fast shot)
const TRAVEL: i32 = 20;
/// fuse after it arrives
const FUSE: i32 = 180;
const BLAST: i32 = 3;
const FADE: i32 = 8;
/// the flames round the orb: one every FLAME_EVERY frames, on a ring of radius FLAME_RING (the orb's radius 2.5)
const FLAME_EVERY: i32 = 3;
const FLAME_RING: f32 = 2.3;
/// the fire rising off its top: one every FIRE_EVERY frames, FIRE_Y above the centre, spread +-FIRE_SPREAD across
const FIRE_EVERY: i32 = 2;
const FIRE_Y: f32 = 1.8;
const FIRE_SPREAD: f32 = 1.3;
const FIRE_SIZE: f32 = 0.5;
/// flames at its bottom, licking up its sides: one every BOTTOM_EVERY frames, BOTTOM_Y below the centre
const BOTTOM_EVERY: i32 = 2;
const BOTTOM_Y: f32 = 1.9;
const BOTTOM_SPREAD: f32 = 1.6;
const BOTTOM_SIZE: f32 = 0.38;
const TOUCH_SIZE: f32 = 3.6;
/// (damage, kbg, bkb, blast size): tap / held
const HIT_TAP: (f32, i32, i32, f32) = (9.0, 65, 40, 8.0);
const HIT_HIGH: (f32, i32, i32, f32) = (13.0, 70, 48, 10.0);

/// the orb's one hitbox (explosion knockback away from its centre): the touch size, or the blast's
unsafe fn orb_attack(weapon: &mut L2CWeaponCommon, high: bool, size: f32) {
    let (dmg, kbg, bkb, _) = if high { HIT_HIGH } else { HIT_TAP };
    macros::ATTACK(weapon, 0, 0, Hash40::new("top"), dmg, 70, kbg, 0, bkb, size, 0.0, 0.0, 0.0, None, None, None, 1.0,
                   1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false,
                   false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false,
                   Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_FIRE,
                   *ATTACK_REGION_BOMB);
}

unsafe extern "C" fn w_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(weapon.module_accessor, SituationKind(*SITUATION_KIND_AIR), *WEAPON_KINETIC_TYPE_NONE,
                                *GROUND_CORRECT_KIND_NONE as u32, GroundCliffCheckKind(0), false, 0, 0, 0, 0);
    0.into()
}

unsafe extern "C" fn w_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w = weapon.module_accessor;
    let k = W.claim(w);
    let owner = owner_of(w);
    let e = entry(owner);
    let (to, high) = SHOT[e];
    let lr = PostureModule::lr(owner);
    let op = *PostureModule::pos(owner);
    W_OWNER[k] = e;
    W_FROM[k] = (op.x + lr * SPAWN.0, op.y + SPAWN.1);
    W_TO[k] = to;
    W_HIGH[k] = high;
    W_AGE[k] = 0;
    W_BLAST[k] = 0;
    W_DETONATE[k] = false;
    W_FIZZLE[k] = false;
    W_FADE[k] = 0;
    OWN[e] = Some(k);
    PostureModule::set_pos(w, &Vector3f { x: W_FROM[k].0, y: W_FROM[k].1, z: op.z });
    PostureModule::set_lr(w, lr);
    PostureModule::update_rot_y_lr(w);
    ModelModule::set_scale(w, 0.4);
    MotionModule::change_motion(w, Hash40::new("regular"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(w_loop as *const () as _))
}

unsafe fn w_remove(weapon: &mut L2CWeaponCommon, k: usize) -> L2CValue {
    if OWN[W_OWNER[k]] == Some(k) {
        OWN[W_OWNER[k]] = None;
    }
    W.free(k);
    remove_weapon(weapon);
    1.into()
}

unsafe extern "C" fn w_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w = weapon.module_accessor;
    let k = W.find(w);
    let z = (*PostureModule::pos(w)).z;
    if W_BLAST[k] > 0 {
        W_BLAST[k] -= 1;
        return if W_BLAST[k] == 0 { w_remove(weapon, k) } else { 0.into() };
    }
    if W_FADE[k] > 0 {
        W_FADE[k] -= 1;
        ModelModule::set_scale(w, W_FADE[k] as f32 / FADE as f32 * if W_HIGH[k] { 1.2 } else { 1.0 });
        return if W_FADE[k] == 0 { w_remove(weapon, k) } else { 0.into() };
    }
    if W_FIZZLE[k] {
        // no hitbox, a small puff, shrinks away
        AttackModule::clear_all(w);
        burst(w, *PostureModule::pos(w), 0.3);
        W_FADE[k] = FADE;
        return 0.into();
    }
    W_AGE[k] += 1;
    let age = W_AGE[k];
    // glide out of his hand (ease-out, growing to full size), then hover calmly - a small slow bob and a faint pulse
    let (x, y, scale) = if age <= TRAVEL {
        let u = age as f32 / TRAVEL as f32;
        let ease = 1.0 - (1.0 - u).powi(3);
        (W_FROM[k].0 + (W_TO[k].0 - W_FROM[k].0) * ease, W_FROM[k].1 + (W_TO[k].1 - W_FROM[k].1) * ease,
         0.4 + 0.6 * ease)
    } else {
        let t = (age - TRAVEL) as f32;
        (W_TO[k].0, W_TO[k].1 + 0.2 * (t * 0.08).sin(), 1.0 + 0.03 * (t * 0.2).sin())
    };
    PostureModule::set_pos(w, &Vector3f { x, y, z });
    ModelModule::set_scale(w, scale * if W_HIGH[k] { 1.2 } else { 1.0 });
    if age == TRAVEL {
        orb_attack(weapon, W_HIGH[k], TOUCH_SIZE);    // in place: now it is a mine
    }
    // it BURNS: bigger flames rising off its top every FIRE_EVERY frames, spread across the top; small ones licking
    // up all round it (a ring, golden-angle steps, every FLAME_EVERY); flames at its BOTTOM licking up its sides
    // (every BOTTOM_EVERY); the core one every 12
    let size = scale * if W_HIGH[k] { 1.2 } else { 1.0 };
    if age % FIRE_EVERY == 0 {
        let a = age as f32 * 1.61803;
        burst(w, Vector3f { x: x + FIRE_SPREAD * size * a.sin(), y: y + FIRE_Y * size, z }, FIRE_SIZE * size);
    }
    if age % FLAME_EVERY == 0 {
        let a = age as f32 * 2.39996;
        burst(w, Vector3f { x: x + FLAME_RING * size * a.cos(), y: y + FLAME_RING * size * a.sin(), z }, 0.28 * size);
    }
    if age % BOTTOM_EVERY == 1 {
        let a = age as f32 * 0.7548;
        burst(w, Vector3f { x: x + BOTTOM_SPREAD * size * a.sin(), y: y - BOTTOM_Y * size, z }, BOTTOM_SIZE * size);
    }
    if age % 12 == 0 {
        burst(w, Vector3f { x, y, z }, 0.35 * size);
    }
    if MotionModule::is_end(w) {
        MotionModule::change_motion(w, Hash40::new("regular"), 0.0, 1.0, false, 0.0, false, false);
    }
    if contact(w) || W_DETONATE[k] || age >= TRAVEL + FUSE {
        // the blast: the hitbox swells, a green fireball, a bang
        let size = if W_HIGH[k] { HIT_HIGH.3 } else { HIT_TAP.3 };
        orb_attack(weapon, W_HIGH[k], size);
        let at = Vector3f { x, y, z };
        burst(w, at, size * 0.13);
        burst(w, Vector3f { x: x + 2.0, y: y + 1.3, z }, size * 0.08);
        burst(w, Vector3f { x: x - 2.0, y: y - 0.7, z }, size * 0.08);
        SoundModule::play_se(w, Hash40::new("se_common_bomb_m"), true, false, false, false,
                             smash::app::enSEType(0));
        ModelModule::set_scale(w, 0.0);
        W_BLAST[k] = BLAST;
    }
    0.into()
}

unsafe extern "C" fn w_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

/// clone the orb (must run before any agent is installed)
pub fn install_weapon() {
    let c = smashline::clone_weapon("dolly", "genie", *WEAPON_KIND_MARIO_FIREBALL, false);
    unsafe {
        GENIE_ID = c.generate_id;
    }
    Agent::new("dolly_genie")
        .status(Pre, 0, w_pre)
        .status(Main, 0, w_main)
        .status(End, 0, w_end)
        .acmd("game_regular", no_script, Low)
        .acmd("effect_regular", no_script, Low)
        .acmd("sound_regular", no_script, Low)
        .install();
}

pub fn install(agent: &mut Agent) {
    install_status(agent, &[*FIGHTER_STATUS_KIND_SPECIAL_LW, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_LW_COMMAND],
                   genie_pre, down_b_main, down_b_end);
    install_acmd(agent, "speciallwgenie", no_script, effect_genie, sound_genie, expression_genie);
    install_acmd(agent, "speciallwgenieh", no_script, effect_genie_h, sound_genie_h, expression_genie_h);
}
