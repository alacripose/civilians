// The facility's sound, played from authored files. `civilians_game_contract.md:1243` the side
// project requires authored and spatially grounded audio; `:1245` lists what the architecture must
// support: ambient layers, spatialised machine sounds, footsteps and interaction sounds, mechanical
// signatures, sound occlusion, environmental propagation, entity movement, silence.
//
// Every sound is a file under `public/sound/`, made once by `tools/make-sound.mjs` and committed.
// Nothing here synthesises a sound: this module places the files, and the placement is what the
// contract asks for. A placed source is a panner whose level is divided by the core's own sight line
// (`civ_sound_loss`), so the wall that hides a machine also muffles it.
//
// The sound the player hears is the sound the entity hears: the core reports the loudest noise and
// where it is (`civ_noise_kind/x/z/loudness`), and this module plays that one at that place. The
// entity's own movement is the same noise, and the entity ignores it because it is its own.
//
// No words. No music: `:419` music is rare and this build has none.
import * as THREE from 'three';

export type Machines = { mesh: THREE.Mesh }[];

/** The core's own answers, as the page reads them. */
export type SoundCore = {
  civ_sound_loss(
    ax: number,
    ay: number,
    az: number,
    bx: number,
    by: number,
    bz: number,
  ): number;
  civ_noise_kind(): number;
  civ_noise_x(): number;
  civ_noise_z(): number;
  civ_noise_loudness(): number;
  civ_player_x(): number;
  civ_player_z(): number;
  civ_entity_x(): number;
  civ_entity_y(): number;
  civ_entity_z(): number;
};

type Voice = {
  source: AudioBufferSourceNode | null;
  gain: GainNode;
  panner: PannerNode;
  last: THREE.Vector3;
};

/** The procedural graph the page had before the files existed. It is kept as the fallback for a
 *  page whose sound files do not load, and it is never started beside the files. */
export type Fallback = { start(): void; place(machines: Machines, entity: THREE.Mesh): void };

const NAMES = [
  'vent',
  'machine_porter',
  'machine_fitter',
  'machine_sweeper',
  'entity_move',
  'step_walk',
  'step_crouch',
  'door_shut',
] as const;

export function makeAudio(civ: SoundCore, camera: THREE.PerspectiveCamera, fallback: Fallback) {
  let ctx: AudioContext | null = null;
  let master: GainNode | null = null;
  let vent: GainNode | null = null;
  const buffers: Partial<Record<(typeof NAMES)[number], AudioBuffer>> = {};
  const machines: Voice[] = [];
  let entity: Voice | null = null;
  let loading: Promise<void> | null = null;
  let usingFiles = false;
  let lastStep = 0;
  let lastDoor = 0;

  const pannerFor = () => {
    const p = ctx!.createPanner();
    p.panningModel = 'HRTF';
    p.distanceModel = 'inverse';
    p.refDistance = 2;
    return p;
  };

  const loss = (x: number, y: number, z: number) => {
    const e = camera.position;
    return civ.civ_sound_loss(e.x, e.y, e.z, x, y, z);
  };

  // A placed one-shot: a footstep, a shut door, the entity's weight. The level divides by the wall
  // loss, so a sound behind a wall is a sound that arrives quieter.
  const play = (name: (typeof NAMES)[number], level: number, at?: [number, number, number]) => {
    if (!ctx || !master) return;
    const buffer = buffers[name];
    if (!buffer) return;
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    const gain = ctx.createGain();
    gain.gain.value = level;
    if (at) {
      const p = pannerFor();
      p.positionX.value = at[0];
      p.positionY.value = at[1];
      p.positionZ.value = at[2];
      source.connect(gain).connect(p).connect(master);
      gain.gain.value = level / (1 + 2.2 * loss(at[0], at[1], at[2]));
    } else {
      source.connect(gain).connect(master);
    }
    source.start();
  };

  // A placed loop: a machine's signature, the entity's movement. Silent until the thing moves.
  const loop = (name: (typeof NAMES)[number], level: number, at: [number, number, number]): Voice => {
    const panner = pannerFor();
    const gain = ctx!.createGain();
    gain.gain.value = 0;
    const source = ctx!.createBufferSource();
    source.buffer = buffers[name] ?? null;
    source.loop = true;
    source.connect(gain).connect(panner).connect(master!);
    source.start();
    panner.positionX.value = at[0];
    panner.positionY.value = at[1];
    panner.positionZ.value = at[2];
    return { source, gain, panner, last: new THREE.Vector3(1e9, 0, 0) };
  };

  const load = async () => {
    if (!ctx || loading) return loading ?? Promise.resolve();
    loading = (async () => {
      try {
        const base = document.baseURI;
        const loaded = await Promise.all(
          NAMES.map(async (name) => {
            const res = await fetch(new URL(`sound/${name}.wav`, base));
            if (!res.ok) throw new Error(`${name}: ${res.status}`);
            return [name, await ctx!.decodeAudioData(await res.arrayBuffer())] as const;
          }),
        );
        for (const [name, buffer] of loaded) buffers[name] = buffer;
        // The beds: ventilation and the building's rumble, then a signature per machine.
        vent = ctx.createGain();
        vent.gain.value = 0.22;
        const air = ctx.createBufferSource();
        air.buffer = buffers.vent ?? null;
        air.loop = true;
        air.connect(vent).connect(master!);
        air.start();
        const roles = ['machine_porter', 'machine_fitter', 'machine_sweeper'] as const;
        for (const role of roles) machines.push(loop(role, 0.6, [0, 0, 0]));
        entity = loop('entity_move', 0.55, [0, 0, 0]);
        usingFiles = true;
      } catch (err) {
        // A page whose files did not arrive still makes sound: the procedural graph is the
        // fallback, and the failure is reported rather than hidden.
        console.warn('authored sound unavailable, using the procedural fallback', err);
        fallback.start();
      }
    })();
    return loading;
  };

  const start = () => {
    if (ctx) return;
    const Ctor =
      window.AudioContext ??
      (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!Ctor) return;
    ctx = new Ctor();
    void ctx.resume();
    master = ctx.createGain();
    master.gain.value = 0.8;
    master.connect(ctx.destination);
    void load();
  };

  const place = (machineMeshes: Machines, entityMesh: THREE.Mesh) => {
    if (!ctx || !master) return;
    if (!usingFiles) {
      fallback.place(machineMeshes, entityMesh);
      return;
    }
    const now = ctx.currentTime;
    for (let i = 0; i < machines.length && i < machineMeshes.length; i++) {
      const v = machines[i];
      const p = machineMeshes[i].mesh.position;
      v.panner.positionX.value = p.x;
      v.panner.positionY.value = p.y;
      v.panner.positionZ.value = p.z;
      const moved = v.last.distanceTo(p) > 0.002;
      v.last.copy(p);
      v.gain.gain.setTargetAtTime(moved ? 0.5 / (1 + 1.8 * loss(p.x, p.y, p.z)) : 0, now, 0.06);
    }
    if (entity) {
      const p = entityMesh.position;
      entity.panner.positionX.value = p.x;
      entity.panner.positionY.value = p.y;
      entity.panner.positionZ.value = p.z;
      const moved = entity.last.distanceTo(p) > 0.004;
      entity.last.copy(p);
      entity.gain.gain.setTargetAtTime(
        moved ? 0.7 / (1 + 2.2 * loss(p.x, p.y, p.z)) : 0,
        now,
        0.08,
      );
    }
    // The loudest noise in the world, played where the core says it is. A footstep is the
    // civilian's own and a door is in the room; both are the same noise the entity can hear.
    const kind = civ.civ_noise_kind();
    const loud = civ.civ_noise_loudness();
    if (kind === 1 && now - lastStep > 0.26) {
      lastStep = now;
      play(loud > 0.2 ? 'step_walk' : 'step_crouch', loud > 0.2 ? 0.55 : 0.22);
    }
    if (kind === 3 && now - lastDoor > 0.4) {
      lastDoor = now;
      play('door_shut', 0.7, [civ.civ_noise_x(), 1.0, civ.civ_noise_z()]);
    }
  };

  /// What the page is actually playing, and the wall loss each placed source was given. A sound
  /// cannot be seen in a still and cannot be heard in a headless run, so it is measured instead.
  const measure = (machineMeshes: Machines, entityMesh: THREE.Mesh) => ({
    started: !!ctx,
    authored: usingFiles,
    sources: usingFiles ? 5 + machines.length : 0,
    vent: vent ? Number(vent.gain.value.toFixed(4)) : 0,
    machine_gains: machines.map((v) => Number(v.gain.gain.value.toFixed(4))),
    entity_gain: entity ? Number(entity.gain.gain.value.toFixed(4)) : 0,
    entity_loss: Number(loss(
      entityMesh.position.x,
      entityMesh.position.y,
      entityMesh.position.z,
    ).toFixed(3)),
    machine_loss: machineMeshes.map((m) =>
      Number(
        loss(m.mesh.position.x, m.mesh.position.y, m.mesh.position.z).toFixed(3),
      ),
    ),
  });

  return { start, place, measure };
}
