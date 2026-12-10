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

export type Machines = { mesh: THREE.Object3D }[];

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
export type Fallback = { start(): void; place(machines: Machines, entity: THREE.Object3D): void };

const NAMES = [
  'vent',
  'machine_porter',
  'machine_fitter',
  'machine_sweeper',
  'entity_move',
  'step_walk',
  'step_crouch',
  'door_shut',
  // Phase 7 additions, each one a file `tools/make-sound.mjs` authored: the floor under the boot,
  // the ballast of a lit lamp, a machine that has stopped, the air of the foundry and of the pit,
  // and the breathing of something standing still. `:374`, `:402`, `:419`, `:1245`.
  'step_concrete',
  'step_metal',
  'step_grate',
  'lamp_hum',
  'machine_idle',
  'ambient_foundry',
  'ambient_pit',
  'entity_presence',
] as const;

/** What the page tells the sound about the place the civilian is standing. */
export type SoundPlace = {
  /** The floor the boot lands on: `concrete`, `metal` or `grate`, read from the drawn slab. */
  surface?: 'concrete' | 'metal' | 'grate';
  /** The room the civilian is in, for its own bed of air. */
  space?: string;
  /** Every lamp, with whether it is lit, so the hum is the hum of a lit lamp near the listener. */
  lamps?: { at: THREE.Vector3; on: boolean }[];
};

export function makeAudio(civ: SoundCore, camera: THREE.PerspectiveCamera, fallback: Fallback) {
  let ctx: AudioContext | null = null;
  let master: GainNode | null = null;
  let vent: GainNode | null = null;
  /// **What actually leaves the mix.** A gain of 0.34 is a wire, not a sound: an analyser on the
  /// master reads the samples that reach the output, so a run can say the room is audible and not
  /// only that a source exists.
  let analyser: AnalyserNode | null = null;
  const buffers: Partial<Record<(typeof NAMES)[number], AudioBuffer>> = {};
  const machines: Voice[] = [];
  const idles: Voice[] = [];
  let entity: Voice | null = null;
  let presence: Voice | null = null;
  let lampHum: Voice | null = null;
  const beds: Partial<Record<'ambient_foundry' | 'ambient_pit', GainNode>> = {};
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
        // A machine has two states and two loops: its signature while it works, and the tick of a
        // stopped motor while it stands. `:419` distinctive mechanical signatures, by state.
        for (let i = 0; i < roles.length; i++) idles.push(loop('machine_idle', 0, [0, 0, 0]));
        entity = loop('entity_move', 0.55, [0, 0, 0]);
        // Something standing still is still there: a body near is a breath, and not silence.
        presence = loop('entity_presence', 0, [0, 0, 0]);
        lampHum = loop('lamp_hum', 0, [0, 0, 0]);
        // The districts' own air, under the ventilation bed: a foundry breathes differently from a
        // wet pit, and a bed is what makes a room a room when nothing in it moves.
        for (const name of ['ambient_foundry', 'ambient_pit'] as const) {
          const g = ctx!.createGain();
          g.gain.value = 0;
          const src = ctx!.createBufferSource();
          src.buffer = buffers[name] ?? null;
          src.loop = true;
          src.connect(g).connect(master!);
          src.start();
          beds[name] = g;
        }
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
    analyser = ctx.createAnalyser();
    analyser.fftSize = 2048;
    master.connect(analyser);
    master.connect(ctx.destination);
    void load();
  };

  const place = (machineMeshes: Machines, where: THREE.Object3D, here?: SoundPlace) => {
    if (!ctx || !master) return;
    if (!usingFiles) {
      fallback.place(machineMeshes, where);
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
      const lost = loss(p.x, p.y, p.z);
      v.gain.gain.setTargetAtTime(moved ? 0.5 / (1 + 1.8 * lost) : 0, now, 0.06);
      // **The same machine, stopped** (`:419`): a motor that is not turning ticks. The two loops are
      // placed at the same point and crossfade, so a machine at a stop is still that machine.
      const idle = idles[i];
      if (idle) {
        idle.panner.positionX.value = p.x;
        idle.panner.positionY.value = p.y;
        idle.panner.positionZ.value = p.z;
        idle.gain.gain.setTargetAtTime(moved ? 0 : 0.3 / (1 + 1.8 * lost), now, 0.25);
      }
    }
    if (entity) {
      const p = where.position;
      entity.panner.positionX.value = p.x;
      entity.panner.positionY.value = p.y;
      entity.panner.positionZ.value = p.z;
      const moved = entity.last.distanceTo(p) > 0.004;
      entity.last.copy(p);
      const lost = loss(p.x, p.y, p.z);
      entity.gain.gain.setTargetAtTime(moved ? 0.7 / (1 + 2.2 * lost) : 0, now, 0.08);
      // A body that has stopped is a body that is breathing, and it is placed where it stands.
      if (presence) {
        presence.panner.positionX.value = p.x;
        presence.panner.positionY.value = p.y + 1.0;
        presence.panner.positionZ.value = p.z;
        presence.gain.gain.setTargetAtTime(moved ? 0 : 0.45 / (1 + 2.2 * lost), now, 0.4);
      }
    }
    // **A lit lamp hums** (`:374` the room's own sound). The nearest lit lamp gets the hum, placed
    // at the lamp: a switched lamp is silent, and a hum from across the facility is not a hum.
    if (lampHum && here?.lamps?.length) {
      let best: { at: THREE.Vector3; on: boolean } | null = null;
      let bestD = Infinity;
      for (const lamp of here.lamps) {
        if (!lamp.on) continue;
        const d = lamp.at.distanceTo(camera.position);
        if (d < bestD) {
          bestD = d;
          best = lamp;
        }
      }
      if (best) {
        lampHum.panner.positionX.value = best.at.x;
        lampHum.panner.positionY.value = best.at.y;
        lampHum.panner.positionZ.value = best.at.z;
        lampHum.gain.gain.setTargetAtTime(0.3 / (1 + 2.4 * bestD), now, 0.2);
      } else {
        lampHum.gain.gain.setTargetAtTime(0, now, 0.2);
      }
    }
    // The district's own air under the ventilation bed.
    const foundry = here?.space === 'foundry' ? 0.34 : 0;
    const pit = here?.space === 'the-pit' ? 0.34 : 0;
    beds.ambient_foundry?.gain.setTargetAtTime(foundry, now, 0.5);
    beds.ambient_pit?.gain.setTargetAtTime(pit, now, 0.5);
    // The loudest noise in the world, played where the core says it is. A footstep is the
    // civilian's own and a door is in the room; both are the same noise the entity can hear.
    const kind = civ.civ_noise_kind();
    const loud = civ.civ_noise_loudness();
    if (kind === 1 && now - lastStep > 0.26) {
      lastStep = now;
      // **A footstep is the floor's** (`:1245` footsteps by surface): concrete, plate or grating,
      // read from the slab the boot lands on, and a crouched step is quieter on any of them.
      const surface: (typeof NAMES)[number] =
        here?.surface === 'metal'
          ? 'step_metal'
          : here?.surface === 'grate'
            ? 'step_grate'
            : here?.surface === 'concrete'
              ? 'step_concrete'
              : loud > 0.2
                ? 'step_walk'
                : 'step_crouch';
      play(loud > 0.2 ? surface : 'step_crouch', loud > 0.2 ? 0.55 : 0.22);
    }
    if (kind === 3 && now - lastDoor > 0.4) {
      lastDoor = now;
      play('door_shut', 0.7, [civ.civ_noise_x(), 1.0, civ.civ_noise_z()]);
    }
  };

  /// What the page is actually playing, and the wall loss each placed source was given. A sound
  /// cannot be seen in a still and cannot be heard in a headless run, so it is measured instead.
  const measure = (machineMeshes: Machines, where: THREE.Object3D) => {
    // The mix's own level at this instant: the RMS of the samples arriving at the output, so a
    // silent graph and a playing one are different numbers.
    let rms = 0;
    if (analyser) {
      const samples = new Float32Array(analyser.fftSize);
      analyser.getFloatTimeDomainData(samples);
      let sum = 0;
      for (const s of samples) sum += s * s;
      rms = Math.sqrt(sum / samples.length);
    }
    return {
    started: !!ctx,
    running: ctx ? ctx.state === 'running' : false,
    rms: Number(rms.toFixed(5)),
    authored: usingFiles,
    sources: usingFiles ? 6 + machines.length * 2 : 0,
    // Every file the page decoded, with its length: the proof that a file loaded and can be
    // played, since a headless run has no ears.
    files: NAMES.filter((name) => buffers[name]).map((name) => ({
      name,
      seconds: Number((buffers[name] as AudioBuffer).duration.toFixed(3)),
    })),
    vent: vent ? Number(vent.gain.value.toFixed(4)) : 0,
    machine_gains: machines.map((v) => Number(v.gain.gain.value.toFixed(4))),
    machine_idle_gains: idles.map((v) => Number(v.gain.gain.value.toFixed(4))),
    entity_gain: entity ? Number(entity.gain.gain.value.toFixed(4)) : 0,
    presence_gain: presence ? Number(presence.gain.gain.value.toFixed(4)) : 0,
    lamp_hum_gain: lampHum ? Number(lampHum.gain.gain.value.toFixed(4)) : 0,
    beds: Object.fromEntries(
      Object.entries(beds).map(([name, g]) => [name, Number(g!.gain.value.toFixed(4))]),
    ),
    entity_loss: Number(loss(
      where.position.x,
      where.position.y,
      where.position.z,
    ).toFixed(3)),
    machine_loss: machineMeshes.map((m) =>
      Number(
        loss(m.mesh.position.x, m.mesh.position.y, m.mesh.position.z).toFixed(3),
      ),
    ),
    };
  };

  return { start, place, measure };
}
