// CIVILIANS — first-person blockout renderer.
//
// The core (Rust, wasm32) owns the world: boxes, the capsule, gravity, doors.
// This file draws the brush list the core hands back and forwards input. It
// never invents geometry: if a box is drawn, the same box collides.

import * as THREE from 'three';
import { makeAudio } from './audio';
import { attachOutline, loadSurfaces, surface as vmatSurface } from './vmat';
// The material vocabulary, the palette, the models, the detail and the dust are the visual
// production pass's (`src/visual.ts`); this file keeps the world, the camera and the input.
import {
  LAMP_TONE,
  MAT_DOOR,
  MAT_DOOR_FOUNDRY,
  MAT_DOOR_PUMP,
  MAT_LAMP,
  MAT_FOUNDRY,
  MAT_GRATE,
  MAT_LAMP_COOL,
  MAT_LAMP_RED,
  MAT_LAMP_SODIUM,
  MAT_STEEL,
  boxGeometry,
  buildDetail,
  doorMark,
  hazardBand,
  ladderSurface,
  makeDust,
  makeEntity,
  makeLampFixture,
  makeMachine,
  makeSteam,
  SURFACES,
  poseEntity,
  surface,
  type BrushRec,
  type EntityRig,
  type LampKind,
  type LampRig,
  type MachineRig,
} from './visual';

type Wasm = {
  memory: WebAssembly.Memory;
  civ_init(): number;
  civ_brush_count(): number;
  civ_brush_ptr(): number;
  civ_brush_pack_len(): number;
  civ_door_count(): number;
  civ_door_brush(i: number): number;
  civ_door_open_at(brush: number): number;
  civ_tick(dt_ms: number, fwd: number, strafe: number, jump: number, crouch: number): number;
  civ_interact(): number;
  civ_entity_x(): number;
  civ_entity_y(): number;
  civ_entity_z(): number;
  civ_entity_facing(): number;
  civ_entity_height(): number;
  civ_entity_seen(): number;
  civ_entity_go(x: number, z: number): void;
  civ_entity_place(x: number, z: number): void;
  civ_lamp_count(): number;
  civ_lamp_on(i: number): number;
  civ_machine_count(): number;
  civ_machine_pack(): number;
  civ_machine_pack_len(): number;
  civ_machine_name_ptr(i: number): number;
  civ_machine_name_len(i: number): number;
  civ_near_door(): number;
  civ_near_lamp(): number;
  civ_look(dx: number, dy: number): void;
  civ_teleport(x: number, y: number, z: number, yaw: number): void;
  civ_player_x(): number;
  civ_player_y(): number;
  civ_player_z(): number;
  civ_player_yaw(): number;
  civ_camera_basis(yaw: number): number;
  civ_player_pitch(): number;
  civ_eye_y(): number;
  civ_drawn_eye_x(): number;
  civ_drawn_eye_y(): number;
  civ_drawn_eye_z(): number;
  civ_vel_x(): number;
  civ_vel_y(): number;
  civ_vel_z(): number;
  civ_save(): number;
  civ_save_ptr(): number;
  civ_load(ptr: number, len: number): number;
  civ_load_buf(len: number): number;
  civ_sound_loss(ax: number, ay: number, az: number, bx: number, by: number, bz: number): number;
  // The loudest sound in the world, and where it is. The sound the page plays is the sound the
  // entity hears. `:488`, `:374`.
  civ_noise_kind(): number;
  civ_noise_x(): number;
  civ_noise_z(): number;
  civ_noise_loudness(): number;
  civ_greetings(): number;
  civ_found(): number;
  civ_central(): number;
  civ_caught(): number;
  civ_crouched(): number;
  civ_hide_spot(): number;
  civ_threat_sight(): number;
  civ_threat_catch(): number;
  civ_threat_speed(): number;
  civ_solid_at(x: number, y: number, z: number): number;
  civ_door_count(): number;
  civ_door_brush(i: number): number;
  civ_door_open_at(brush: number): number;
};

const FLAG_GROUNDED = 1;
const FLAG_CLIMBING = 2;
const FLAG_CROUCHED = 4;

const FLOATS_PER_BRUSH = 9;
const KIND_DOOR = 1;
const KIND_LADDER = 2;
const KIND_LAMP = 3;

// The materials, the palette and the light tones are `src/visual.ts`'s, so the numbers the world
// is painted with live in one place.

type DoorMesh = { brush: number; mesh: THREE.Mesh; axis: 'x' | 'z'; length: number; center: THREE.Vector3 };

type Shot = { pos: [number, number, number]; yaw: number; pitch: number; crouch: boolean };

/// One frame of the walk measurement: the delta, the drawn eye and the body velocity.
type WalkSample = {
  t: number;
  dt: number;
  x: number;
  y: number;
  z: number;
  vx: number;
  vy: number;
  vz: number;
};

// Evidence poses. Each one stands where the feature it shows is visible.
const SHOTS: Record<string, Shot> = {
  'room-a': { pos: [-3.2, 0.0, 10.6], yaw: -0.72, pitch: -0.06, crouch: false },
  // **A true corridor view.** The old `corridor` pose stood at z 2.6 facing the hall's own door,
  // so the still was a door close-up and not the corridor. The shot now stands inside the corridor
  // at its north end and looks its length, both walls and the far door in one frame.
  'corridor': { pos: [0.0, 0.0, -3.4], yaw: 0.0, pitch: 0.02, crouch: false },
  // The old pose, kept under its own name so the earlier before-and-after pairs still have a
  // frame to be compared with.
  'corridor-door': { pos: [0.0, 0.0, 2.6], yaw: 0.0, pitch: 0.0, crouch: false },
  // Down the corridor towards the machine hall, with the corridor's own lamp in the frame: the
  // service route as it reads now.
  'corridor-lamp': { pos: [0.0, 0.0, 3.4], yaw: 3.1416, pitch: 0.0, crouch: false },
  'vertical-link': { pos: [14.2, 0.0, -8.4], yaw: -0.852, pitch: 0.34, crouch: false },
  'duct': { pos: [8.3, 0.0, -9.175], yaw: -1.5708, pitch: 0.0, crouch: true },
  // Under the intake lamp: close enough to reach its switch, eyes up at it, so the still shows
  // the light a lamp gives before and after it is switched.
  'lamp': { pos: [0.0, 0.0, 10.0], yaw: 0.0, pitch: 1.32, crouch: false },
  // Phase 2 evidence poses. Each stands in the district it shows, facing what the district
  // is: its wall, its light and its door. `civilians_game_contract.md:1338`.
  'pump-house': { pos: [-16.5, 0.0, -9.0], yaw: 1.5708, pitch: -0.04, crouch: false },
  'foundry': { pos: [36.5, 0.0, -8.0], yaw: 3.1416, pitch: -0.04, crouch: false },
  'foundry-mezzanine': { pos: [33.5, 3.85, -13.0], yaw: 1.5708, pitch: -0.06, crouch: false },
  'service-duct': { pos: [-10.0, -3.4, -10.4], yaw: -1.5708, pitch: 0.0, crouch: true },
  'ruin': { pos: [0.0, 0.0, 14.0], yaw: 0.0, pitch: -0.06, crouch: false },
  // A machine at work in the machine hall. The shot is held long enough for the porter to walk
  // its route in, because a machine that stood still would prove nothing. `:1359`.
  'machine-hall': { pos: [-3.0, 0.0, -4.4], yaw: 3.1416, pitch: -0.02, crouch: false },
  // The sweeper on the square she keeps, with no reason left to keep it: `:1378`.
  'machine-ritual': { pos: [2.8, 0.0, 9.6], yaw: 3.1416, pitch: -0.06, crouch: false },
  // Two machines turned to each other at the intake door: the exchange starts a fifth of a second
  // in, so the still is taken early enough to catch it. `:1367` Conversations.
  'machine-talk': { pos: [5.0, 0.0, 11.2], yaw: 3.34, pitch: -0.08, crouch: false },
  // The porter's alcove, west of the intake hall: a bunk, a coat, a tin, a stool, its own light.
  'personal-space': { pos: [-4.3, 0.0, 5.75], yaw: -1.5708, pitch: -0.04, crouch: false },
  // The shift board, its missing row, the card rack and the open locker, on the intake hall's east
  // wall. `:1387` institutional traces.
  'traces': { pos: [1.6, 0.0, 9.4], yaw: 1.5708, pitch: 0.01, crouch: false },
  // Both records of one shift in one frame: the card rack at the left, the board at the right.
  'records': { pos: [2.6, 0.0, 8.4], yaw: 1.62, pitch: 0.0, crouch: false },
  // The locker bank from the floor, at the reach of a hand: the civilian can shut the open leaf.
  'locker': { pos: [3.3, 0.0, 9.6], yaw: 1.5708, pitch: -0.02, crouch: false },
  // Down on the floor of the porter's alcove, at the tin under the bunk: `:1391` a discovery that
  // is not on the way.
  'discovery': { pos: [-7.0, 0.0, 5.55], yaw: -1.5708, pitch: -0.34, crouch: true },
  // The rack from the floor, close enough to count its cards: `:1399` the same room after the find.
  'rack': { pos: [3.0, 0.0, 8.2], yaw: 1.5708, pitch: 0.0, crouch: false },
  // The material pass in the intake hall: painted steel board and lockers, concrete walls, the plan
  // on the wall, and the far doorway. `:307` materials, `:322` desaturated palette.
  'hall-pass': { pos: [2.0, 0.0, -9.0], yaw: 1.5708, pitch: -0.03, crouch: false },
  // The foundry, the far end of the walk: the last district the route reaches. Phase 7 `:1465`.
  'foundry-walk': { pos: [33.0, 0.0, -12.5], yaw: 0.0, pitch: 0.1, crouch: false },
  // The fourth district's discovery: the tally on the rubble ramp in the ruined wing. `:1435`.
  'ruin-tally': { pos: [0.0, 0.0, 17.0], yaw: -2.28, pitch: -0.15, crouch: false },
  // A discovery in another district: the fitter's tin in the pump house alcove. Phase 6 `:1435`.
  'fitter-tin': { pos: [-14.0, 0.0, -13.2], yaw: 0.0, pitch: -0.22, crouch: false },
  // The entity at the shut door it heard: `:488` a bang is a place to go.
  'door-noise': { pos: [0.0, 0.0, 5.2], yaw: 0.0, pitch: -0.02, crouch: false },
  // The entity in the crawl duct: the vent route a standing body cannot take. `:494`, `:1423`.
  'vent': { pos: [12.2, 0.0, -9.2], yaw: -1.5708, pitch: 0.0, crouch: true },
  // The helper in the hiding place with the civilian: `:1423`, `:1424`.
  'swept': { pos: [-7.3, 0.0, 10.6], yaw: 1.5708, pitch: 0.0, crouch: true },
  // Inside a hiding place, looking out: §7.4 `:483`, `:496`, `:498`.
  'hiding': { pos: [-6.9, 0.0, 10.6], yaw: 1.5708, pitch: 0.02, crouch: true },
  // The folded body in the low hatch, seen from inside the service stub (`:1420`).
  'hatch': { pos: [-6.7, 0.0, 10.4], yaw: 1.5708, pitch: -0.02, crouch: true },
  // The entity that comes looking, seen across the hall (`:1404`): the wide frame, for the route
  // and the distance, and a close frame for what the body is, which crops it.
  'entity': { pos: [3.2, 0.0, 9.8], yaw: -2.75, pitch: -0.03, crouch: false },
  'entity-wide': { pos: [-4.6, 0.0, 8.6], yaw: 1.5708, pitch: -0.02, crouch: false },
  // **The wall shadow, in shot.** The body is placed three metres from the intake hall's west wall
  // and sent at it, and this camera stands east of it and a little south, so one frame holds the
  // body and the patch it throws ahead of itself on the wall. The pose comes from the page's own
  // numbers: `tools/probe-shadow.mjs` found the shadow first visible at (−6.24, 1.05, 10.96) with
  // the body at (−3.17, 9.82). `:355` nothing whole in a room.
  'entity-wall': { pos: [0.6, 0.0, 7.4], yaw: -1.087, pitch: 0.05, crouch: false },
  // **Its shadow on the wall in front of the civilian.** The body stands two metres from the intake
  // hall's south wall and looks at it; the thing that comes looking walks at him from the hall, and
  // the frame holds the shadow it throws past him while the body itself is still behind the
  // camera. `:355` the shadow before the body, and `:1404` what comes looking.
  'hall-wall': { pos: [2.0, 0.0, 6.4], yaw: 2.45, pitch: 0.06, crouch: false },
  // The facility's own machines, which do not walk: a pump in the pump house, a press and a hoist
  // in the foundry, a control cabinet in the machine hall (`:1221`-`:1232`).
  // From the pit's own floor, far enough back that the pump is the subject and not the piece of
  // plant the old camera stood beside.
  'plant': { pos: [-19.2, -3.4, -11.6], yaw: -1.51, pitch: -0.04, crouch: false },
  // The press from the south-east, where the ram's gap and the flywheel are in one frame: the
  // machine is where it was built, only the camera moved (`:1221`-`:1232`).
  'foundry-plant': { pos: [32.6, 0.0, -10.6], yaw: -1.77, pitch: 0.0, crouch: false },
  // The control cabinet in the machine hall, from the front of its own panel.
  'cabinet': { pos: [-4.5, 0.0, -4.8], yaw: -1.86, pitch: 0.03, crouch: false },
  'hoist': { pos: [33.5, 0.0, -9.0], yaw: 2.28, pitch: -0.02, crouch: false },
  // The porter's rounds bring it to the board once the card is out (`:1401`).
  'board-watch': { pos: [0.2, 0.0, 9.6], yaw: 1.5708, pitch: -0.02, crouch: false },
  // **The cause and its consequence in one frame.** The fifth card out of the tin fills the rack,
  // and the porter's route gains the board stop; this pose holds the rack (the state) and the
  // board with the porter at it (the behaviour) together. `:1401`, `:1468`, `:1470`.
  'board-card': { pos: [1.7, 0.0, 9.0], yaw: 1.5708, pitch: -0.03, crouch: false },
  // The pump house's sump from its lip: the shaft, the ladder and the floor below. `:1455`.
  'pit-shaft': { pos: [-17.0, 0.0, -9.0], yaw: -1.5708, pitch: -0.52, crouch: false },
};

const SAVE_KEY = "civilians.save";

// The save belongs to the world: the core writes the bytes and the page only keeps them, so a
// reload finds the same lamp states and door positions. `civilians_game_contract.md:1321` names
// the save and load foundation, and `:1335` asks that a lighting change be persisted.
function loadSavedWorld(civ: Wasm): number {
  let raw = "";
  try {
    raw = localStorage.getItem(SAVE_KEY) ?? "";
  } catch {
    return 0;
  }
  if (!raw) return 0;
  const blob = Uint8Array.from(atob(raw), (c) => c.charCodeAt(0));
  const ptr = civ.civ_load_buf(blob.length);
  new Uint8Array(civ.memory.buffer, ptr, blob.length).set(blob);
  return civ.civ_load(ptr, blob.length) !== 0 ? blob.length : 0;
}

function keepWorld(civ: Wasm): number {
  const len = civ.civ_save();
  const ptr = civ.civ_save_ptr();
  const blob = new Uint8Array(civ.memory.buffer, ptr, len).slice();
  let text = "";
  for (const byte of blob) text += String.fromCharCode(byte);
  try {
    localStorage.setItem(SAVE_KEY, btoa(text));
  } catch {
    return 0;
  }
  return len;
}

async function loadWasm(): Promise<Wasm> {
  const url = `${import.meta.env.BASE_URL}civilians_core.wasm`;
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`cannot load ${url}: ${res.status}`);
  }
  const bytes = await res.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  return instance.exports as unknown as Wasm;
}

// One mesh and one light per lamp, in brush order, so lamp index i in the core is entry i here.
let lampMeshes: THREE.Mesh[] = [];
let lampLights: THREE.PointLight[] = [];
/// Each lamp's lit power and panel colour, so a switched lamp comes back to its district's own
/// light and not to one warm value shared by every district.
let lampTone: Array<{ power: number; bulb: number }> = [];
// Which kind of light each lamp is, so its fixture and its spread are that kind's (`:332`).
let lampKind: LampKind[] = [];
/// The housings, halos and light shafts, in the same brush order, so a switched lamp takes its
/// fixture's glow and shaft with it.
let lampFixtures: LampRig[] = [];

/// Everything the scene build put on screen, so a world that moved a brush can be redrawn.
/// Measured 2026-12-10: the build ran before the save was loaded, so a card carried out of the tin
/// stayed drawn where it was and the rack showed four of five cards after a reload.
const worldMeshes: THREE.Object3D[] = [];

function buildScene(scene: THREE.Scene, civ: Wasm): DoorMesh[] {
  const add = (o: THREE.Object3D) => {
    scene.add(o);
    worldMeshes.push(o);
  };
  const count = civ.civ_brush_count();
  const packLen = civ.civ_brush_pack_len();
  if (packLen !== count * FLOATS_PER_BRUSH) {
    throw new Error(`brush pack ${packLen} != ${count} * ${FLOATS_PER_BRUSH}`);
  }
  const pack = new Float32Array(civ.memory.buffer, civ.civ_brush_ptr(), packLen).slice();

  // The material vocabulary is the contract's own (`:307`) and the treatment is section 5's
  // (`:319`): each brush is drawn with its family's map, and the maps are painted once and shared.
  // The brush list is also kept as records, because the detail pass reads the world from the same
  // numbers the collision does.
  const doors: DoorMesh[] = [];
  lampMeshes.length = 0;
  lampLights.length = 0;
  lampTone.length = 0;
  lampKind.length = 0;
  lampFixtures.length = 0;
  const recs: BrushRec[] = [];

  for (let i = 0; i < count; i++) {
    const o = i * FLOATS_PER_BRUSH;
    const min: [number, number, number] = [pack[o], pack[o + 1], pack[o + 2]];
    const max: [number, number, number] = [pack[o + 3], pack[o + 4], pack[o + 5]];
    const kind = pack[o + 6];
    const mat = pack[o + 8];
    const size: [number, number, number] = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    if (size[0] <= 0 || size[1] <= 0 || size[2] <= 0) continue;
    recs.push({ min, max, kind, mat });

    const center = new THREE.Vector3(
      (min[0] + max[0]) * 0.5,
      (min[1] + max[1]) * 0.5,
      (min[2] + max[2]) * 0.5,
    );
    // A door is one leaf and wears one painted band at its foot, so its map covers the leaf once.
    // Measured 2026-12-10: at the generic 2 m tile a 2.4 m leaf showed the hazard band twice, and
    // the second one sat across the top of the door.
    const isDoorLeaf = mat === MAT_DOOR || mat === MAT_DOOR_PUMP || mat === MAT_DOOR_FOUNDRY;
    const geometry = boxGeometry(size[0], size[1], size[2], isDoorLeaf ? Math.max(1, size[1]) : 2);

    if (kind === KIND_LAMP) {
      const tone = LAMP_TONE[mat] ?? LAMP_TONE[MAT_LAMP];
      const lamp = new THREE.Mesh(
        geometry,
        new THREE.MeshBasicMaterial({ color: tone.bulb }),
      );
      lamp.position.copy(center);
      add(lamp);
      const light = new THREE.PointLight(tone.light, tone.power, tone.range, 2);
      light.position.copy(center);
      add(light);
      // The fixture is the lamp's: housing, guard, halo and the shaft of lit air. They go out with
      // the bulb, so a switched lamp is a dark housing and not a lit housing over a dark room
      // (`:326`, `:333`).
      // The kind is the district's, read from the material the core gave the lamp: a sodium lamp is
      // a caged bulkhead, a cool one a work trough, a red one a small guard (`:332`).
      const kind: LampKind =
        mat === MAT_LAMP_SODIUM
          ? 'sodium'
          : mat === MAT_LAMP_COOL
            ? 'cool'
            : mat === MAT_LAMP_RED
              ? 'red'
              : 'warm';
      const fixture = makeLampFixture(tone, center, kind);
      add(fixture.group);
      lampKind.push(kind);
      // The switch lives in the core. The page keeps the drawn things per lamp, in brush
      // order, so index i here is lamp i there: a lamp the civilian switches goes dark and the
      // save brings it back lit. `civilians_game_contract.md:1335`.
      lampMeshes.push(lamp);
      lampLights.push(light);
      lampTone.push({ power: tone.power, bulb: tone.bulb });
      lampFixtures.push(fixture);
      continue;
    }

    // A thin concrete slab is the floor: `floor.vmat` is the surface a civilian stands on, and
    // every other concrete brush is a wall.
    // Any wide, thin slab is a floor, whatever the core calls its material: the foundry's floor
    // is a foundry brush, and it is still the surface a civilian stands on.
    const slab = kind === 0 && size[1] <= 0.35 && size[0] >= 2.5 && size[2] >= 2.5;
    let materialForMesh = slab ? vmatSurface('floor') : surface(mat);
    if (kind === KIND_LADDER) materialForMesh = ladderSurface();

    const mesh = new THREE.Mesh(geometry, materialForMesh);
    mesh.position.copy(center);
    // The floor's own material, for the boot that lands on it (`:1245` footsteps by surface). The
    // drawn slab is always `floor.vmat`, so the brush's material is the only record of plate,
    // grating or concrete, and it is kept on the mesh the sound ray will hit.
    if (slab) {
      mesh.userData.floor =
        mat === MAT_STEEL || mat === MAT_FOUNDRY
          ? 'metal'
          : mat === MAT_GRATE
            ? 'grate'
            : 'concrete';
    }
    add(mesh);
    // The `.vmat` decides whether this surface has an ink outline; the mesh only gives it a shape.
    attachOutline(mesh, Math.hypot(size[0], size[1], size[2]));

    if (kind === KIND_DOOR) {
      const axis: 'x' | 'z' = size[0] >= size[2] ? 'x' : 'z';
      // A leaf is two faces and a room on each side, so everything painted on it is painted on
      // both: measured 2026-12-10, a mark on one face was behind the leaf when the still was taken
      // from the other room, and the door read as a plain slab.
      const face = (axis === 'x' ? size[2] : size[0]) / 2;
      const across = axis === 'x' ? size[0] * 0.86 : size[2] * 0.86;
      for (const side of [1, -1]) {
        // The district's mark: a square, a triangle, three bars. A mark and not a word, because
        // `:1584` forbids invented prose and a shape cannot invent lore.
        const mark = doorMark(mat);
        mark.rotation.y = axis === 'x' ? (side < 0 ? Math.PI : 0) : (side * Math.PI) / 2;
        mark.position.set(
          axis === 'x' ? 0 : side * (face + 0.006),
          0.12,
          axis === 'x' ? side * (face + 0.006) : 0,
        );
        mesh.add(mark);
        // A push band and a handle, the two things a hand tells about a door (`:319`).
        const band = new THREE.Mesh(boxGeometry(across, 0.1, 0.03, 0.5), surface(MAT_STEEL));
        band.position.set(
          axis === 'x' ? 0 : side * (face + 0.02),
          0.1,
          axis === 'x' ? side * (face + 0.02) : 0,
        );
        if (axis === 'z') band.rotation.y = Math.PI / 2;
        mesh.add(band);
        const handle = new THREE.Mesh(boxGeometry(0.045, 0.28, 0.055, 0.5), surface(MAT_STEEL));
        handle.position.set(
          axis === 'x' ? across * 0.32 : side * (face + 0.05),
          -0.05,
          axis === 'x' ? side * (face + 0.05) : across * 0.32,
        );
        mesh.add(handle);
        // The painted band at the foot (`:1234` a marking).
        const stripe = hazardBand((axis === 'x' ? size[0] : size[2]) - 0.12);
        stripe.rotation.y = axis === 'x' ? (side < 0 ? Math.PI : 0) : (side * Math.PI) / 2;
        stripe.position.set(
          axis === 'x' ? 0 : side * (face + 0.008),
          -size[1] / 2 + 0.2,
          axis === 'x' ? side * (face + 0.008) : 0,
        );
        mesh.add(stripe);
      }
      doors.push({
        brush: i,
        mesh,
        axis,
        length: axis === 'x' ? size[0] : size[2],
        center: center.clone(),
      });
    }
  }

  // Pipes, cables, painted lanes, warning beacons, instrument panels and the foundry's gantry.
  // Nothing here collides: it lies on or in a brush that does.
  buildDetail(recs, add);
  // The brush list, for a probe that must place a prop on the floor the core actually has: the
  // drawn world and the collided world are the same list (`:307`), so it is the honest map.
  (window as unknown as { __civRecs?: BrushRec[] }).__civRecs = recs.slice();

  return doors;
}

/// One model per machine, in brush order: the page draws the core's machine list and keeps no
/// position of its own, so a drawn machine is where the core stepped it. `:1360`. The model is the
/// role's (`:1227`), so a porter, a fitter and a sweeper are not one box in three colours.
type MachineMesh = { mesh: THREE.Object3D; rig: MachineRig };

function buildMachines(scene: THREE.Scene, civ: Wasm): MachineMesh[] {
  const count = civ.civ_machine_count();
  civ.civ_machine_pack();
  if (civ.civ_machine_pack_len() !== count * 9) {
    throw new Error(`machine pack ${civ.civ_machine_pack_len()} != ${count} * 9`);
  }
  const pack = new Float32Array(civ.memory.buffer, civ.civ_machine_pack(), count * 9).slice();
  const out: MachineMesh[] = [];
  for (let i = 0; i < count; i++) {
    const o = i * 9;
    const role = Math.round(pack[o + 6]);
    const rig = makeMachine(role, [pack[o + 3], pack[o + 4], pack[o + 5]]);
    // The pack gives the body's centre, so the model stands its feet on the floor.
    rig.group.position.set(pack[o], pack[o + 1] - pack[o + 4], pack[o + 2]);
    rig.group.rotation.y = -pack[o + 8];
    scene.add(rig.group);
    out.push({ mesh: rig.group, rig });
  }
  return out;
}

/// The entity that comes looking: an anatomy and a pose, drawn where the core stepped it. `:1404`
/// it has no position of its own on this side of the seam, and `:355` keeps it mostly a silhouette.
function buildEntity(scene: THREE.Scene, civ: Wasm): EntityRig {
  const rig = makeEntity();
  rig.root.position.set(civ.civ_entity_x(), civ.civ_entity_y(), civ.civ_entity_z());
  scene.add(rig.root);
  // The wall shadow is placed in world space by `updateEntity`, so it belongs to the scene and not
  // to the body's own transform.
  scene.add(rig.ahead);
  return rig;
}

/// The walk phase of the entity: accumulated from the distance the core moved it, so the legs are
/// tied to the body's own travel and not to the frame rate. A body that is not moving does not
/// walk, and a body the core folded into a hatch folds with it.
let entityWalk = 0;
const entityPrev = new THREE.Vector3(1e9, 0, 0);
// One ray from the body to the wall it walks at, reused every frame.
const entityRay = new THREE.Raycaster(new THREE.Vector3(), new THREE.Vector3(0, 0, 1), 0, 3.4);

function updateEntity(civ: Wasm, rig: EntityRig, dt: number): void {
  const x = civ.civ_entity_x();
  const y = civ.civ_entity_y();
  const z = civ.civ_entity_z();
  const height = civ.civ_entity_height();
  const step = Math.hypot(x - entityPrev.x, z - entityPrev.z);
  // A placement is not a walk: a jump of more than a stride starts the phase again.
  if (step > 2.0) entityWalk = 0;
  else entityWalk += step * 3.4;
  entityPrev.set(x, y, z);
  rig.root.position.set(x, y, z);
  const facing = civ.civ_entity_facing();
  rig.root.rotation.y = -facing;
  poseEntity(rig, height, entityWalk, dt > 0 ? step / dt : 0);
  // **The shadow before the body** (`:355`). One ray from the body's chest along its facing, and
  // the shadow goes up on whatever it is walking at, so a room can show the shadow of something
  // that has not come into it yet. Nothing here moves the body: it is the light and the geometry.
  const dirX = Math.cos(facing);
  const dirZ = Math.sin(facing);
  entityRay.ray.origin.set(x, y + 1.05, z);
  entityRay.ray.direction.set(dirX, 0, dirZ);
  entityRay.near = 0;
  entityRay.far = 3.4;
  const hit = entityRay.intersectObjects(worldMeshes, false)[0];
  if (hit && hit.distance < 3.4 && hit.face) {
    const normal = hit.face.normal.clone().transformDirection(hit.object.matrixWorld);
    rig.ahead.position.copy(hit.point).addScaledVector(normal, 0.035);
    rig.ahead.lookAt(hit.point.clone().add(normal));
    rig.ahead.scale.setScalar(0.85 + Math.min(0.6, hit.distance * 0.18));
    // Nearer the wall, darker the shadow, but never so faint that a frame cannot show it: a
    // shadow three metres away is still a person standing between the light and the wall.
    (rig.ahead.material as THREE.MeshBasicMaterial).opacity =
      0.5 + 0.4 * (1 - hit.distance / 3.4);
    rig.ahead.visible = true;
  } else {
    rig.ahead.visible = false;
  }
  // Where the wall shadow went, so a still can report it instead of a reader hoping: `1` and the
  // point it stands on, or `0` when the body has no wall within its reach.
  (window as unknown as { __civEntityShadow: number[] }).__civEntityShadow = rig.ahead.visible
    ? [1, rig.ahead.position.x, rig.ahead.position.y, rig.ahead.position.z, hit!.distance]
    : [0, 0, 0, 0, hit ? hit.distance : -1];
}

/// What the player sees of the threat: a thin red edge while it has the body in sight, and the
/// full frame when it is caught. The state is the core's; the page does not keep a second copy.
/// No words: `:285` keeps the page bare, and `:1471` asks for the balance, not a counter.
function paintThreat(civ: Wasm): void {
  const seen = civ.civ_entity_seen() === 1;
  const caught = civ.civ_caught() === 1;
  document.body.classList.toggle('is-seen', seen && !caught);
  document.body.classList.toggle('is-caught', caught);
}

function updateMachines(civ: Wasm, machines: MachineMesh[], last: THREE.Vector3[]): void {
  if (!machines.length) return;
  const count = machines.length;
  const pack = new Float32Array(civ.memory.buffer, civ.civ_machine_pack(), count * 9);
  for (let i = 0; i < count; i++) {
    const o = i * 9;
    const mesh = machines[i].mesh;
    const y = pack[o + 1] - pack[o + 4];
    mesh.position.set(pack[o], y, pack[o + 2]);
    mesh.rotation.y = -pack[o + 8];
    // A machine that is going somewhere turns its wheels and its broom; a machine standing at a
    // stop does not. `:1359` a machine at work is a machine that moves.
    const here = last[i];
    const distance = Math.hypot(mesh.position.x - here.x, mesh.position.z - here.z);
    if (distance < 2.0) machines[i].rig.spin(distance);
    here.copy(mesh.position);
  }
}

function updateDoors(doors: DoorMesh[], civ: Wasm) {
  for (const d of doors) {
    // The core shrinks the door collider from its max edge as it opens, so the
    // drawn leaf slides by the same amount in the same direction.
    const slide = d.length * civ.civ_door_open_at(d.brush);
    d.mesh.position.copy(d.center);
    if (d.axis === 'x') {
      d.mesh.position.x -= slide;
    } else {
      d.mesh.position.z -= slide;
    }
  }
}

function resize(renderer: THREE.WebGLRenderer, camera: THREE.PerspectiveCamera) {
  const w = window.innerWidth;
  const h = window.innerHeight;
  renderer.setSize(w, h, false);
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  camera.aspect = w / Math.max(1, h);
  camera.updateProjectionMatrix();
}

// The landing page belongs to the family page writer: it carries the brief and the
// family contour, and has no place to hand the game a viewport. So the renderer
// creates the one element it draws into, plus its own readouts, and leaves every
// element the writer owns exactly as it is.
/// Whether the page was asked for the developer readouts. Off for every player.
function debugUi(): boolean {
  return new URLSearchParams(window.location.search).has('debug');
}

function mountDom(): void {
  const body = document.body;
  if (!document.querySelector('#view')) {
    const canvas = document.createElement('canvas');
    canvas.id = 'view';
    canvas.setAttribute('aria-label', 'CIVILIANS blockout; click the view to look');
    body.prepend(canvas);
  }

  const slot = (id: string): HTMLElement => {
    let el = document.getElementById(id);
    if (!el) {
      el = document.createElement('div');
      el.id = id;
      // A slot the game paints is a surface, so it carries the family contour. The
      // runtime refuses a painted element with no `data-contour` and strips its paint
      // (`surface-not-nine-slice`), which is why a readout with its own background was
      // refused by the page's own audit.
      el.dataset.contour = 'card';
      body.append(el);
    }
    return el;
  };

  // The contract names no readout, no crosshair and no hint line: `civilians_game_contract.md:285`
  // refuses a persistent interface and constant directions, and nothing in sections 4.4 or 5
  // names a panel. A player therefore sees none of them; `?debug` turns them on for a developer.
  if (!debugUi()) return;

  slot('crosshair');

  const hud = slot('hud');
  if (!document.getElementById('hud-pos')) {
    const head = document.createElement('b');
    head.textContent = 'CIVILIANS';
    const sub = document.createElement('span');
    sub.className = 'dim';
    sub.textContent = ' blockout · phase 0';
    const grid = document.createElement('div');
    grid.className = 'grid';
    for (const [label, id] of [
      ['pos', 'hud-pos'],
      ['state', 'hud-state'],
      ['door', 'hud-door'],
    ] as const) {
      const key = document.createElement('span');
      key.className = 'dim';
      key.textContent = label;
      const value = document.createElement('span');
      value.id = id;
      value.textContent = '—';
      grid.append(key, value);
    }
    hud.replaceChildren(head, sub, grid);
  }

  const lock = slot('lock');
  if (!lock.textContent) {
    const click = document.createElement('span');
    click.textContent = 'click';
    lock.append(click, document.createTextNode(' the view to look · Esc releases'));
  }
}

async function main() {
  mountDom();
  const canvas = document.querySelector<HTMLCanvasElement>('#view');
  if (!canvas) throw new Error('no canvas');
  const hudPos = document.querySelector<HTMLElement>('#hud-pos');
  const hudState = document.querySelector<HTMLElement>('#hud-state');
  const hudDoor = document.querySelector<HTMLElement>('#hud-door');
  const lock = document.querySelector<HTMLElement>('#lock');

  const civ = await loadWasm();
  // The material reader is the `.vmat` files': every surface the level draws with is read and its
  // textures decoded before a single brush is built, so a missing surface stops the page instead of
  // drawing a guessed colour.
  await loadSurfaces(SURFACES);

  const renderer = new THREE.WebGLRenderer({ canvas, antialias: false });
  // `:330` darkness must not be a black screen or a universal visibility penalty: the far fog is a
  // desaturated grey so a corridor reads as shape and not as a hole, and the near plane starts past
  // the room the civilian is in.
  renderer.setClearColor(0x141a1e, 1);
  const scene = new THREE.Scene();
  scene.fog = new THREE.Fog(0x141a1e, 26, 78);
  // **Every space carries its own fill and its own ambience** (`civilians_game_contract.md:324`,
  // `:332`, `:334`). One hemisphere light for the whole facility made the pit as open as the
  // foundry and every room the same colour. A low global light now holds only the silhouette, and
  // each space has a fill of its own colour and strength, standing where the space is: the room a
  // surface is in is part of what lights it.
  scene.add(new THREE.HemisphereLight(0x7f8b96, 0x241f1a, 0.6));
  const globalFill = new THREE.AmbientLight(0x39424a, 0.26);
  scene.add(globalFill);
  // The spaces, at the height a body's eye reads them, with the colour and the strength each one
  // gets from what happens in it. `:324` intake hall, corridor, foundry, pump house, the pit, the
  // ruin; `:332` the machine hall is the foundry's own half of the walk.
  const SPACES: Array<{
    name: string;
    at: [number, number, number];
    colour: number;
    power: number;
    range: number;
  }> = [
    { name: 'intake-hall', at: [0, 2.5, 9.0], colour: 0x9fb3c0, power: 15, range: 26 },
    { name: 'corridor', at: [0, 2.2, -0.5], colour: 0xbcae94, power: 7, range: 16 },
    { name: 'machine-hall', at: [0, 2.5, -9.0], colour: 0x92a0ab, power: 13, range: 26 },
    { name: 'pump-house', at: [-19.5, 2.4, -9.0], colour: 0x94aaa4, power: 12, range: 24 },
    { name: 'the-pit', at: [-21.5, -1.7, -9.0], colour: 0x77888f, power: 6, range: 14 },
    { name: 'foundry', at: [33.5, 2.8, -9.0], colour: 0xb09880, power: 16, range: 30 },
    { name: 'ruin', at: [0, 2.4, 16.0], colour: 0x6f7d84, power: 5, range: 20 },
  ];
  const spaceFills = SPACES.map((s) => {
    const light = new THREE.PointLight(s.colour, s.power, s.range, 2);
    light.position.set(s.at[0], s.at[1], s.at[2]);
    scene.add(light);
    return { name: s.name, light };
  });

  // The family lens: 70 degrees vertical and a 0.1 m near plane (`Camera::standard`,
  // `shploingus-clean/crates/voxel-client/src/camera.rs:96-100`). The far plane stays this
  // facility own, because the family one is derived from its level-of-detail ladder and this
  // world has none.
  const camera = new THREE.PerspectiveCamera(70, 1, 0.1, 220);
  camera.rotation.order = 'YXZ';

  civ.civ_init();
  let doors = buildScene(scene, civ);
  const machines = buildMachines(scene, civ);
  const entityRig = buildEntity(scene, civ);
  // The entity's own `.vmat` carries the outline flag; a body that is rarely seen whole (`:355`)
  // must still read as a body at the edge of a frame.
  entityRig.root.traverse((o) => {
    if ((o as THREE.Mesh).isMesh) attachOutline(o as THREE.Mesh, 0.4);
  });
  // Where each machine stood last frame, so its wheels turn at the speed it actually travels.
  const lastMachinePos = machines.map((m) => m.mesh.position.clone());
  // Dust in the air, carried in a box around the viewer (`:1231`).
  const dust = makeDust();
  scene.add(dust.points);
  // Steam at the vents (`:1229` vapour): the pump's gland in the pit, the press pit in the
  // foundry, a leaking joint over the corridor, a floor drain in the intake hall. Vapour where
  // the facility works, so a room's air is the room's.
  const steam = makeSteam([
    [-22.0, -3.35, -11.0],
    [34.6, 0.05, -9.2],
    [-1.5, 2.05, -2.4],
    [5.6, 0.05, 6.4],
  ]);
  scene.add(steam.group);
  // A read of the air, so a still is backed by counts: how many particles the room's float has,
  // how many puffs the plumes are built from, and how many lamps carry dust in their beam.
  (window as unknown as { __civAir?: () => unknown }).__civAir = () => ({
    dust: (dust.points.geometry.getAttribute('position') as THREE.BufferAttribute).count,
    steamPuffs: steam.group.children.length,
    steamVisible: steam.group.children.filter((c) => c.visible).length,
    shaftsWithDust: lampFixtures.filter((f) => f.group.children.some((c) => c instanceof THREE.Points)).length,
    lamps: lampFixtures.length,
  });
  // The air, on the frame clock: the room's float, the plumes, and each lamp's own beam dust.
  const stepAtmosphere = (dt: number) => {
    dust.update(dt, camera.position);
    steam.update(dt, camera);
    for (const fixture of lampFixtures) fixture.update(dt);
  };
  // A reload restores the world the last visit saved: the same lamps, the same doors. It comes
  // after the scene build because the lamp list is filled by the brush pack, and a save names the
  // lamps the world has.
  const restored = loadSavedWorld(civ);
  // A loading save can move a brush (the card out of the tin, `:1399`), so the drawn world is built
  // again from the pack the load left. The machines own their own positions and are not rebuilt.
  const rebuildWorld = () => {
    for (const o of worldMeshes) scene.remove(o);
    worldMeshes.length = 0;
    // The geometry and the materials are shared by size and by family, so they outlive a rebuild:
    // disposing them here disposed the world's own boxes for the next build.
    doors = buildScene(scene, civ);
  };
  if (restored > 0) rebuildWorld();
  // The one world change that moves a brush is a reach, not a key the world knows about: answer it
  // and redraw, so what the civilian sees matches what the core did.
  const reach = () => {
    const answer = civ.civ_interact();
    if (answer === 2000) rebuildWorld();
    return answer;
  };

  // The facility's sound. `civilians_game_contract.md:370` audio is a primary world-information
  // system: `:374` ambient rumbling and ventilation, `:402` entity movement through walls, `:419`
  // machine signatures, `:1245` spatialised machine sounds, footsteps, occlusion, propagation.
  // Every placed source goes through one panner and one wall loss, and the wall loss is the
  // core's own sight line (`civ_sound_loss`), so the level falls where the geometry does.
  // No words and no music: the contract asks for rare music and this has none.
  // The procedural graph, kept as the fallback for a page whose authored files do not load. It is
  // never started beside the files: `audio` below plays one or the other.
  const fallback = (() => {
    let ctx: AudioContext | null = null;
    let master: GainNode | null = null;
    let rumble: GainNode | null = null;
    let vent: GainNode | null = null;
    type Voice = { osc: OscillatorNode; gain: GainNode; panner: PannerNode; last: THREE.Vector3 };
    const machines: Voice[] = [];
    let entity: Voice | null = null;
    let lastStep = 0;
    let lastBang = 0;

    const pannerFor = () => {
      const p = ctx!.createPanner();
      p.panningModel = "HRTF";
      p.distanceModel = "inverse";
      p.refDistance = 2;
      return p;
    };

    // One short hit, placed at a point: a footstep, a door, the entity's weight.
    const hit = (freq: number, level: number, seconds: number, at?: [number, number, number]) => {
      if (!ctx || !master) return;
      const now = ctx.currentTime;
      const osc = ctx.createOscillator();
      osc.type = "triangle";
      osc.frequency.value = freq;
      const filter = ctx.createBiquadFilter();
      filter.type = "lowpass";
      filter.frequency.value = 420;
      const gain = ctx.createGain();
      gain.gain.setValueAtTime(0, now);
      gain.gain.linearRampToValueAtTime(level, now + 0.008);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + seconds);
      const out = ctx.createGain();
      if (at) {
        const p = pannerFor();
        const eye = camera.position;
        const loss = civ.civ_sound_loss(eye.x, eye.y, eye.z, at[0], at[1], at[2]);
        p.positionX.value = at[0];
        p.positionY.value = at[1];
        p.positionZ.value = at[2];
        out.gain.value = 1 / (1 + 2.2 * loss);
        osc.connect(filter).connect(gain).connect(p).connect(out).connect(master);
      } else {
        osc.connect(filter).connect(gain).connect(out).connect(master);
      }
      osc.start(now);
      osc.stop(now + seconds + 0.02);
    };

    const start = () => {
      if (ctx) return;
      const Ctor =
        window.AudioContext ??
        (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
      if (!Ctor) return;
      ctx = new Ctor();
      ctx.resume();
      master = ctx.createGain();
      master.gain.value = 0.7;
      master.connect(ctx.destination);
      // Low industrial rumbling: two detuned sines an octave apart.
      rumble = ctx.createGain();
      rumble.gain.value = 0.055;
      rumble.connect(master);
      for (const [freq, level] of [[43, 0.6], [87, 0.25]] as const) {
        const osc = ctx.createOscillator();
        osc.type = "sine";
        osc.frequency.value = freq;
        const g = ctx.createGain();
        g.gain.value = level;
        osc.connect(g).connect(rumble);
        osc.start();
      }
      // Ventilation: filtered noise, the one sound that never stops.
      const seconds = 2;
      const buffer = ctx.createBuffer(1, ctx.sampleRate * seconds, ctx.sampleRate);
      const data = buffer.getChannelData(0);
      let seed = 1;
      for (let i = 0; i < data.length; i++) {
        seed = (seed * 16807) % 2147483647;
        data[i] = (seed / 2147483647) * 2 - 1;
      }
      const noise = ctx.createBufferSource();
      noise.buffer = buffer;
      noise.loop = true;
      const band = ctx.createBiquadFilter();
      band.type = "bandpass";
      band.frequency.value = 760;
      band.Q.value = 0.7;
      vent = ctx.createGain();
      vent.gain.value = 0.02;
      noise.connect(band).connect(vent).connect(master);
      noise.start();
      // A machine's own signature: a sawtooth under a low filter, placed where it stands.
      const roles = [71, 63, 88];
      for (let i = 0; i < 3; i++) {
        const osc = ctx.createOscillator();
        osc.type = "sawtooth";
        osc.frequency.value = roles[i] ?? 66;
        const filter = ctx.createBiquadFilter();
        filter.type = "lowpass";
        filter.frequency.value = 380;
        const gain = ctx.createGain();
        gain.gain.value = 0;
        const panner = pannerFor();
        osc.connect(filter).connect(gain).connect(panner).connect(master);
        osc.start();
        machines.push({ osc, gain, panner, last: new THREE.Vector3(1e9, 0, 0) });
      }
      // The entity: a low tone under a slow pulse, muffled by every wall it is behind.
      const osc = ctx.createOscillator();
      osc.type = "sine";
      osc.frequency.value = 38;
      const lfo = ctx.createOscillator();
      lfo.type = "sine";
      lfo.frequency.value = 0.7;
      const depth = ctx.createGain();
      depth.gain.value = 6;
      lfo.connect(depth).connect(osc.frequency);
      lfo.start();
      const filter = ctx.createBiquadFilter();
      filter.type = "lowpass";
      filter.frequency.value = 220;
      const gain = ctx.createGain();
      gain.gain.value = 0;
      const panner = pannerFor();
      osc.connect(filter).connect(gain).connect(panner).connect(master);
      osc.start();
      entity = { osc, gain, panner, last: new THREE.Vector3(1e9, 0, 0) };
    };

    /// One frame of the world's sound: what the core says is loudest, and where every machine and
    /// the entity are.
    const place = (machineMeshes: MachineMesh[], where: THREE.Object3D) => {
      if (!ctx || !master) return;
      const now = ctx.currentTime;
      const eye = camera.position;
      // The machines: they hum while they walk and are quiet while they wait.
      for (let i = 0; i < machines.length && i < machineMeshes.length; i++) {
        const v = machines[i];
        const p = machineMeshes[i].mesh.position;
        v.panner.positionX.value = p.x;
        v.panner.positionY.value = p.y;
        v.panner.positionZ.value = p.z;
        const moved = v.last.distanceTo(p) > 0.002;
        v.last.copy(p);
        const loss = civ.civ_sound_loss(eye.x, eye.y, eye.z, p.x, p.y, p.z);
        const level = moved ? 0.05 / (1 + 1.8 * loss) : 0;
        v.gain.gain.setTargetAtTime(level, now, 0.06);
      }
      // The entity: audible only while it moves, and the walls take it down.
      if (entity) {
        const p = where.position;
        entity.panner.positionX.value = p.x;
        entity.panner.positionY.value = p.y;
        entity.panner.positionZ.value = p.z;
        const moved = entity.last.distanceTo(p) > 0.004;
        entity.last.copy(p);
        const loss = civ.civ_sound_loss(eye.x, eye.y, eye.z, p.x, p.y, p.z);
        entity.gain.gain.setTargetAtTime(moved ? 0.16 / (1 + 2.2 * loss) : 0, now, 0.1);
      }
      // What the civilian does and what it hears: the core names the loudest noise and where it is.
      const kind = civ.civ_noise_kind();
      if (kind === 1 && now - lastStep > 0.28) {
        // A footstep of its own body, at its own feet: a crouched step is quieter, which is the
        // same number the core gives the entity to hear. `:488`, `:7` footsteps.
        lastStep = now;
        const loud = civ.civ_noise_loudness();
        hit(loud > 0.2 ? 120 : 88, loud > 0.2 ? 0.06 : 0.02, 0.09);
      }
      if (kind === 3 && now - lastBang > 0.5) {
        lastBang = now;
        const at: [number, number, number] = [civ.civ_noise_x(), 0.8, civ.civ_noise_z()];
        hit(58, 0.28, 0.35, at);
      }
    };
    /// What the page is actually playing, and the wall loss it used: a sound cannot be seen in a
    /// still and cannot be heard in a headless run, so the graph is measured instead of described.
    const measure = (machineMeshes: MachineMesh[], where: THREE.Object3D) => {
      const eye = camera.position;
      return {
        started: !!ctx,
        sources: ctx ? 4 + machines.length : 0,
        machine_gains: machines.map((v) => Number(v.gain.gain.value.toFixed(4))),
        entity_gain: entity ? Number(entity.gain.gain.value.toFixed(4)) : 0,
        entity_loss: Number(
          civ
            .civ_sound_loss(eye.x, eye.y, eye.z, where.position.x, where.position.y, where.position.z)
            .toFixed(3),
        ),
        machine_loss: machineMeshes.map((m) =>
          Number(
            civ
              .civ_sound_loss(eye.x, eye.y, eye.z, m.mesh.position.x, m.mesh.position.y, m.mesh.position.z)
              .toFixed(3),
          ),
        ),
        rumble: rumble ? Number(rumble.gain.value.toFixed(4)) : 0,
        vent: vent ? Number(vent.gain.value.toFixed(4)) : 0,
      };
    };
    return { start, place, measure };
  })();

  // The authored files, placed in the room: see `src/audio.ts`. The fallback is handed over so a
  // page without the files still makes sound, and the page reports which one it is using.
  const audio = makeAudio(civ, camera, fallback);

  (window as unknown as { __civAudio?: () => unknown }).__civAudio = () =>
    audio.measure(machines, entityRig.root);

  // Probe hooks for the evidence run: the state a still cannot show, read from the page.
  const probe = window as unknown as { __civLamps?: () => number[]; __civSave?: () => number };
  probe.__civLamps = () => {
    const out: number[] = [];
    for (let i = 0; i < civ.civ_lamp_count(); i++) out.push(civ.civ_lamp_on(i));
    return out;
  };
  probe.__civSave = () => civ.civ_save();
  // A play session's instrument: where the body is, what it stands at, what it has found and
  // whether the central story stands. Nothing here is drawn; `:285` keeps the page bare.
  // The collision world, for a play session that must find a route: the core's own solid test at
  // chest and knee height, not a map kept beside it.
  (probe as unknown as { __civSolid?: (x: number, z: number) => number }).__civSolid = (x, z) =>
    civ.civ_solid_at(x, 0.9, z) || civ.civ_solid_at(x, 0.35, z) ? 1 : 0;
  (probe as unknown as { __civPlay?: () => unknown }).__civPlay = () => ({
    x: civ.civ_player_x(),
    z: civ.civ_player_z(),
    yaw: civ.civ_player_yaw(),
    near: civ.civ_near_door(),
    found: civ.civ_found(),
    central: civ.civ_central() === 1,
    save: civ.civ_save(),
    locked: document.pointerLockElement !== null,
    // The pose and the place: a hiding run reports the place it is in and the posture that lets
    // it in, not a claim that a place is safe. `:483`, `:490`.
    crouched: civ.civ_crouched() === 1,
    hide: civ.civ_hide_spot(),
    entity: [civ.civ_entity_x(), civ.civ_entity_z()],
    // How far each door is open, so a play session knows whether the leaf at its hand is already
    // out of the way instead of pressing the key that toggles it back.
    doors: Array.from({ length: civ.civ_door_count() }, (_, i) =>
      Number(civ.civ_door_open_at(civ.civ_door_brush(i)).toFixed(2)),
    ),
  });
  (probe as unknown as { __civNear?: () => number[] }).__civNear = () => [
    civ.civ_near_lamp(),
    civ.civ_near_door(),
    civ.civ_player_x(),
    civ.civ_player_z(),
  ];
  // The threat's own readout: what it sees, what it has caught, the gap, and the numbers the core
  // holds. `:1471` names the balance, so a run reports these and not a description of them.
  (probe as unknown as { __civThreat?: () => unknown }).__civThreat = () => {
    const px = civ.civ_player_x();
    const pz = civ.civ_player_z();
    const ex = civ.civ_entity_x();
    const ez = civ.civ_entity_z();
    return {
      caught: civ.civ_caught() === 1,
      seen: civ.civ_entity_seen() === 1,
      gap: Number(Math.hypot(ex - px, ez - pz).toFixed(3)),
      sight: civ.civ_threat_sight(),
      catch: civ.civ_threat_catch(),
      speed: civ.civ_threat_speed(),
      entity: [Number(ex.toFixed(3)), Number(ez.toFixed(3))],
      player: [Number(px.toFixed(3)), Number(pz.toFixed(3))],
    };
  };
  // Where a threat run starts the body it is measuring. The player is never placed: every metre of
  // the run is walked with the keys. A still or a probe uses these, and the evidence says so.
  (probe as unknown as { __civEntityPlace?: (x: number, z: number) => void }).__civEntityPlace = (x, z) =>
    civ.civ_entity_place(x, z);
  (probe as unknown as { __civEntityGo?: (x: number, z: number) => void }).__civEntityGo = (x, z) =>
    civ.civ_entity_go(x, z);
  // The walk measurement: one real W key held for a stated time, sampled every frame, so the
  // delta, the position step and the velocity are read as numbers and not guessed from a still.
  // `legacy` draws from the step eye, which is what the page did before the port, so one build
  // measures both.
  let samples: WalkSample[] | null = null;
  const walkProbe = probe as unknown as {
    __civRecord?: (
      seconds: number,
      legacy: boolean,
      at?: [number, number, number],
    ) => Promise<WalkSample[]>;
  };
  walkProbe.__civRecord = (seconds, legacy, at) =>
    new Promise((resolve) => {
      legacyEye = legacy;
      samples = [];
      if (at) civ.civ_teleport(at[0], 0, at[1], at[2]);
      keys.add("KeyW");
      const start = performance.now();
      const poll = () => {
        if (performance.now() - start < seconds * 1000) {
          requestAnimationFrame(poll);
          return;
        }
        keys.delete("KeyW");
        const out = samples ?? [];
        samples = null;
        legacyEye = false;
        resolve(out);
      };
      requestAnimationFrame(poll);
    });
  void restored;
  resize(renderer, camera);
  window.addEventListener('resize', () => resize(renderer, camera));

  const keys = new Set<string>();
  const isDown = (...codes: string[]) => codes.some((c) => keys.has(c));

  window.addEventListener('keydown', (e) => {
    keys.add(e.code);
    if (e.code === 'KeyE' && !e.repeat) {
      reach();
      // A change the civilian makes is kept at once, so a reload is not a lost switch.
      keepWorld(civ);
    }
    if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space'].includes(e.code)) {
      e.preventDefault();
    }
  });
  window.addEventListener('keyup', (e) => keys.delete(e.code));
  window.addEventListener('blur', () => keys.clear());

  // **The pointer lock is a guest, never a claim on the owner's mouse.** A tool may open the page
  // with `?nolock`: a real click still starts the audio, and the canvas never asks for the lock. It
  // is the root fix for the 2026-12-11 fault where a headed capture click clipped Ala's cursor; it
  // is a query guard, not a hidden control. A page without the query behaves as before.
  const noLock = new URLSearchParams(window.location.search).has('nolock');
  let looking = false;
  const setLock = (on: boolean) => {
    looking = on;
    lock?.classList.toggle('hidden', on);
    // The brief the page writer generated steps aside while the pointer is held.
    document.body.classList.toggle('playing', on);
    if (!on) keys.clear();
  };
  canvas.addEventListener('click', () => {
    audio.start();
    if (!noLock && !document.pointerLockElement) canvas.requestPointerLock();
  });
  document.addEventListener('pointerlockchange', () => setLock(document.pointerLockElement === canvas));
  document.addEventListener('mousemove', (e) => {
    if (!looking) return;
    civ.civ_look(e.movementX, e.movementY);
  });

  const camPos = new THREE.Vector3();
  // The drawn camera, in the family terms. The eye is the **interpolated** eye of the two
  // most recent steps (`motion::Player::interpolated_eye`), so 20 Hz physics is not drawn as
  // 20 Hz jumps — that was the assumption that made the walk stutter. The orientation is the
  // family basis `(right, up, forward)` (`camera.rs::basis`), which at zero roll is a look-at
  // with the world up, rather than a Three.js Euler.
  const camTarget = new THREE.Vector3();
  let legacyEye = false;
  const placeCamera = () => {
    if (legacyEye) {
      // What the page did before the port: the step eye and the step position.
      camPos.set(civ.civ_player_x(), civ.civ_eye_y(), civ.civ_player_z());
    } else {
      camPos.set(civ.civ_drawn_eye_x(), civ.civ_drawn_eye_y(), civ.civ_drawn_eye_z());
    }
    camera.position.copy(camPos);
    // The basis is the core's, not a copy: `civ_camera_basis` is the same function the walk
    // reads, so the view and the keys cannot disagree. Four floats: forward x, forward z,
    // right x, right z.
    const basisPtr = civ.civ_camera_basis(civ.civ_player_yaw());
    const basis = new Float32Array(civ.memory.buffer, basisPtr, 4);
    const [fwdX, fwdZ] = basis;
    const pitch = civ.civ_player_pitch();
    const sp = Math.sin(pitch);
    const cp = Math.cos(pitch);
    camTarget.set(camPos.x + fwdX * cp, camPos.y + sp, camPos.z + fwdZ * cp);
    camera.up.set(0, 1, 0);
    camera.lookAt(camTarget);
  };

  const readState = (flags: number) => {
    const bits: string[] = [];
    if (flags & FLAG_GROUNDED) bits.push('grounded');
    if (flags & FLAG_CLIMBING) bits.push('on ladder');
    if (flags & FLAG_CROUCHED) bits.push('crouched');
    if (!(flags & FLAG_GROUNDED) && !(flags & FLAG_CLIMBING)) bits.push('airborne');
    return bits.join(' · ') || 'falling';
  };

  const paintHud = (flags: number) => {
    if (hudPos) {
      hudPos.textContent = `${civ.civ_player_x().toFixed(2)}, ${civ
        .civ_player_y()
        .toFixed(2)}, ${civ.civ_player_z().toFixed(2)}`;
    }
    if (hudState) hudState.textContent = readState(flags);
    if (hudDoor) {
      const d = civ.civ_near_door();
      if (d < 0) {
        hudDoor.textContent = 'out of reach';
      } else {
        const open = civ.civ_door_open_at(civ.civ_door_brush(d));
        hudDoor.textContent = `${open > 0.5 ? 'open' : 'closed'} · E to move`;
      }
    }
  };

  // The light a lamp state gives: lit is a warm light and a bright panel; off is no light and a
  // dark panel. This is the change the civilian observes and the save keeps. `:1335` of the game
  // contract asks for it. A lamp near the thing that comes looking also loses most of its power
  // and stutters, so the light is manipulable by a threat as well as by the civilian (`:334`).
  // Where the civilian is standing, as the sound needs it: the floor under the boot, the room's
  // name, and every lamp with its state. One downward ray, one nearest-space read.
  const floorRay = new THREE.Raycaster();
  const placeInfo = () => {
    floorRay.ray.origin.copy(camera.position);
    floorRay.ray.direction.set(0, -1, 0);
    floorRay.near = 0;
    floorRay.far = 2.4;
    const hit = floorRay.intersectObjects(worldMeshes, false)[0];
    const surface = (hit?.object.userData.floor ?? 'concrete') as 'concrete' | 'metal' | 'grate';
    let space = 'intake-hall';
    let best = Infinity;
    for (const s of SPACES) {
      const d = Math.hypot(camera.position.x - s.at[0], camera.position.z - s.at[2]);
      if (d < best) {
        best = d;
        space = s.name;
      }
    }
    return {
      surface,
      space,
      lamps: lampLights.map((l, i) => ({ at: l.position, on: civ.civ_lamp_on(i) !== 0 })),
    };
  };

  const applyLamps = (now: number = performance.now() / 1000) => {
    const lampCount = civ.civ_lamp_count();
    const ex = civ.civ_entity_x();
    const ez = civ.civ_entity_z();
    for (let i = 0; i < lampLights.length && i < lampCount; i++) {
      const on = civ.civ_lamp_on(i) !== 0;
      const tone = lampTone[i] ?? { power: 12, bulb: LAMP_TONE[MAT_LAMP].bulb };
      let power = on ? tone.power : 0;
      if (on) {
        const d = Math.hypot(lampLights[i].position.x - ex, lampLights[i].position.z - ez);
        if (d < 9) {
          const near = 1 - d / 9;
          power *= 1 - near * (0.35 + 0.3 * Math.abs(Math.sin(now * 7.3 + i)));
        }
      }
      lampLights[i].intensity = power;
      const material = lampMeshes[i].material as THREE.MeshBasicMaterial;
      material.color.set(on ? tone.bulb : 0x1c1f22);
      lampFixtures[i]?.setOn(on);
    }
  };
  // What each lamp is giving this frame, so a run can measure the threat's effect and not only
  // describe it.
  (window as unknown as { __civLampPower?: () => number[] }).__civLampPower = () =>
    lampLights.map((l) => l.intensity);

  // **What the light is at a point**, summed from the lights that are in the scene: every space's
  // fill and every lamp, with the falloff a Three.js point light uses. `:324` a surface's light is
  // the room's; `:334` a switched lamp changes the light near it and not across the facility. A
  // probe reads two rooms before and after a switch and gets numbers, not a description.
  const lightAt = (x: number, y: number, z: number) => {
    const at = new THREE.Vector3(x, y, z);
    const parts: Array<{ light: string; value: number }> = [];
    let total = globalFill.intensity * 0.5;
    const add = (name: string, l: THREE.PointLight) => {
      const d = Math.max(0.05, l.position.distanceTo(at));
      const cutoff = l.distance > 0 ? l.distance : 1e4;
      const ratio = Math.min(1, d / cutoff);
      const value = (l.intensity * Math.pow(1 - Math.pow(ratio, 4), 2)) / (d * d);
      total += value;
      parts.push({ light: name, value });
    };
    for (const s of spaceFills) add(s.name, s.light);
    for (let i = 0; i < lampLights.length; i++) add(`lamp-${i}`, lampLights[i]);
    return {
      at: [x, y, z],
      total: Number(total.toFixed(4)),
      parts: parts
        .filter((p) => p.value > 0.0005)
        .map((p) => ({ light: p.light, value: Number(p.value.toFixed(4)) })),
    };
  };
  (window as unknown as { __civLightAt?: typeof lightAt }).__civLightAt = lightAt;

  // Two query affordances, for stills taken by a headless browser that cannot move
  // the mouse or hold a key. `?shot=` stands the camera at an evidence pose;
  // `?press=` delivers one real keydown and ticks the world while it is held, so a
  // second still shows the same view after input. Neither changes the world.
  const params = new URLSearchParams(window.location.search);
  const shotName = params.get('shot');
  const press = params.get('press');
  // A still that needs the world to keep running. A pose cannot show an errand — the entity's wall
  // shadow exists only while a body walks at a wall, which takes seconds of the core's own clock —
  // so `run=4.6` starts the ordinary frame loop at this pose and takes the frame 4.6 s into it. The
  // walk is still the core's; the page only waits in front of it.
  let shotRunUntil = 0;
  if (shotName || press) {
    document.body.classList.add('playing');
    lock?.classList.add('hidden');
    const shot = shotName ? SHOTS[shotName] : undefined;
    if (shotName && !shot) throw new Error(`unknown shot: ${shotName}`);
    if (shot) {
      civ.civ_teleport(shot.pos[0], shot.pos[1], shot.pos[2], shot.yaw);
      if (shot.pitch !== 0) civ.civ_look(0, -shot.pitch / 0.0022);
    }
    // A camera the shot table does not have: `?cam=x,y,z&yaw=r&pitch=r` stands the body where the
    // caller says, so a frame can be framed from the geometry a probe reported instead of from a
    // pose guessed in advance. The body is still the core's.
    const cam = params.get('cam');
    if (cam) {
      const [cx, cy, cz] = cam.split(',').map(Number);
      civ.civ_teleport(cx, cy, cz, Number(params.get('yaw') ?? '0') || 0);
      const pitch = Number(params.get('pitch') ?? '0') || 0;
      civ.civ_look(0, -pitch / 0.0022);
    }
    // A still can put the entity on a route the facility's own errand does not take. The walk is
    // still the core's: the page only says where it is going.
    const place = params.get('place');
    if (place) {
      const [x, z] = place.split(',').map(Number);
      civ.civ_entity_place(x, z);
    }
    const go = params.get('go');
    if (go) {
      const [x, z] = go.split(',').map(Number);
      civ.civ_entity_go(x, z);
    }
    if (press && press !== 'KeyE') {
      window.dispatchEvent(new KeyboardEvent('keydown', { code: press }));
    }
    const hold = Math.max(1, Math.min(2400, Number(params.get('hold') ?? '120') || 120));
    const crouch = shot ? shot.crouch : keys.has('ShiftLeft');
    let flags = 0;
    for (let i = 0; i < hold; i++) {
      const fwd = (keys.has('KeyW') ? 1 : 0) - (keys.has('KeyS') ? 1 : 0);
      const strafe = (keys.has('KeyD') ? 1 : 0) - (keys.has('KeyA') ? 1 : 0);
      flags = civ.civ_tick(1000 / 60, fwd, strafe, keys.has('Space') ? 1 : 0, crouch ? 1 : 0);
    }
    // The shot path returns before the input listeners are added, so the one key that changes the
    // world gets the same call the listener makes, after the body has stepped to the pose. A
    // player's E goes through the listener.
    if (press === 'KeyE') {
      // What the key did is reported, so a still can say whether the world changed or the press
      // landed on something else.
      const answer = reach();
      (window as unknown as { __civInteractResult: number }).__civInteractResult = answer;
      keepWorld(civ);
    }
    updateDoors(doors, civ);
    updateMachines(civ, machines, lastMachinePos);
    updateEntity(civ, entityRig, 1 / 60);
    paintThreat(civ);
    stepAtmosphere(1 / 60);
    // Where the entity is, for a still to report: a still that cannot see it can then say where
    // it was instead of implying it was in frame.
    (window as unknown as { __civEntity: number[] }).__civEntity = [
      civ.civ_entity_x(),
      civ.civ_entity_z(),
      civ.civ_entity_height(),
    ];
    placeCamera();
    paintHud(flags);
    applyLamps(0);
    audio.place(machines, entityRig.root, placeInfo());
    renderer.render(scene, camera);
    const run = Math.max(0, Math.min(30, Number(params.get('run') ?? '0') || 0));
    if (run > 0 && !press) {
      // Hand the pose to the frame loop below, which reports the still when the run is over.
      shotRunUntil = performance.now() + run * 1000;
    } else {
      (window as unknown as { __civShotReady: boolean }).__civShotReady = true;
      return;
    }
  }

  let last = performance.now();
  let flags = 0;
  // A frame-time run, for the performance receipt: `?perf=240` measures 240 real frames and
  // leaves the numbers on the page. `:1465` the game meets its performance target on the declared
  // hardware; the number has to come from the page and not from a description of it.
  const perfLeftStart = Math.max(0, Math.min(2000, Number(params.get('perf') ?? '0') || 0));
  let perfLeft = perfLeftStart;
  const perfFrames: number[] = [];
  const frame = (now: number) => {
    // The frame delta goes to the core as it is: Player::advance banks it up to
    // motion::MAX_DT and spends it in whole steps. The 50 ms clamp here was this port in
    // assumption, and it is the other half of the stutter.
    const dt = Math.max(0.0005, (now - last) / 1000);
    last = now;
    const fwd = (isDown('KeyW', 'ArrowUp') ? 1 : 0) - (isDown('KeyS', 'ArrowDown') ? 1 : 0);
    const strafe = (isDown('KeyD', 'ArrowRight') ? 1 : 0) - (isDown('KeyA', 'ArrowLeft') ? 1 : 0);
    const jump = isDown('Space');
    const crouch = isDown('ShiftLeft', 'ShiftRight', 'KeyC');
    flags = civ.civ_tick(dt * 1000, fwd, strafe, jump ? 1 : 0, crouch ? 1 : 0);
    updateDoors(doors, civ);
    updateMachines(civ, machines, lastMachinePos);
    updateEntity(civ, entityRig, dt);
    paintThreat(civ);
    stepAtmosphere(dt);
    // Where the entity is, for a still to report: a still that cannot see it can then say where
    // it was instead of implying it was in frame.
    (window as unknown as { __civEntity: number[] }).__civEntity = [
      civ.civ_entity_x(),
      civ.civ_entity_z(),
      civ.civ_entity_height(),
    ];
    placeCamera();
    paintHud(flags);
    applyLamps(now / 1000);
    audio.place(machines, entityRig.root, placeInfo());
    renderer.render(scene, camera);
    if (perfLeft > 0) {
      perfFrames.push(dt * 1000);
      perfLeft -= 1;
      if (perfLeft === 0) {
        // The first thirty frames are the load and the shader compile, not the page running: the
        // numbers below are the frames after them, and the raw first frame is reported too.
        const raw = perfFrames;
        const steady = raw.slice(30);
        const sorted = [...steady].sort((a, b) => a - b);
        const mean = steady.reduce((a, b) => a + b, 0) / Math.max(1, steady.length);
        const p95 = sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95))] ?? mean;
        const gl = renderer.getContext();
        const info = gl.getExtension('WEBGL_debug_renderer_info');
        (window as unknown as { __civPerf: unknown }).__civPerf = {
          frames: raw.length,
          steady_frames: steady.length,
          mean_ms: Number(mean.toFixed(3)),
          p95_ms: Number(p95.toFixed(3)),
          max_ms: Number((sorted[sorted.length - 1] ?? 0).toFixed(3)),
          first_frame_ms: Number((raw[0] ?? 0).toFixed(3)),
          fps: Number((1000 / mean).toFixed(2)),
          gl_renderer: info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : 'unknown',
          url: window.location.href,
          ua: navigator.userAgent,
        };
      }
    }
    if (shotRunUntil > 0 && now >= shotRunUntil) {
      // The deadline: this frame is the still. The loop stops so the image does not move on
      // between the report and the screenshot.
      shotRunUntil = 0;
      (window as unknown as { __civShotReady: boolean }).__civShotReady = true;
      return;
    }
    if (samples) {
      samples.push({
        t: now,
        dt,
        x: camPos.x,
        y: camPos.y,
        z: camPos.z,
        vx: civ.civ_vel_x(),
        vy: civ.civ_vel_y(),
        vz: civ.civ_vel_z(),
      });
    }
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}

main().catch((err) => {
  const message = String(err?.message ?? err);
  const hud = document.querySelector<HTMLElement>('#hud');
  if (hud) hud.textContent = `CIVILIANS failed to start: ${message}`;
  console.error(err);
});
