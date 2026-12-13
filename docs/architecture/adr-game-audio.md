# Game audio: buses, ducking, streaming, voice priority (ADR E3)

Status: Proposed.

## Context

Audio crates under `crates/audio/`:

- `amigo-audio-api` (`api`): `AudioClipKey`, `AudioSourceId`, `AudioClip{key,mode: OneShot|Looping}`,
  `AudioCue{name,clip,min_interval_seconds}`, `AudioBus{id}`, `AudioCommand::{PlayOnce, StartSource, StopSource, SetParam, SetVolume{bus}, SetMasterVolume}`;
  services `AudioCommandQueue`, `AudioSceneService` (clips, cues, throttle via `mark_cue_played_if_ready`) and
  `AudioStateService` (bus volumes by name, master volume, per-source params, runtime command queue).
- `amigo-audio-mixer` (`mixer`): `AudioMixerService` with `queue_generated_one_shot` and `tick_generated_audio`;
  mixes only generated PC-speaker style clips (`amigo-audio-generated`: `PcSpeakerGenerator`, `PcSpeakerRealtimeState`) into `AudioMixFrame{sample_rate, samples, sources}`.
- `amigo-audio-output` (`output`): `cpal` 0.15 worker (`output/worker.rs`), `tick_audio_runtime`.

Gaps for games:

1. Buses are only named volume scalars; there is no bus graph, mute/solo, or bus effects. `SetVolume` is instant (clicks).
2. No ducking (lower music while voice/SFX plays).
3. No sampled assets: `AudioMixerService` accepts only `GeneratedAudioClip::Pregenerated`; no wav/ogg decoding, no streaming for long music.
4. No voice limit or priority; one-shots are an unbounded `Vec<QueuedOneShotPlayback>`.
5. No fades/crossfades, no spatial pan/attenuation, no pause on focus loss.

## Decision

1. Keep `AudioCommand` as the single entry point; extend (non-breaking additions):
   `FadeVolume{bus, to, seconds}`, `PlayOnce{clip, bus, priority, volume}`, `PlayMusic{clip, bus, crossfade_seconds}`,
   `StopMusic{fade_seconds}`, `SetDucking{rule}`.
2. Buses: `AudioBusGraph` in `amigo-audio-api`: tree rooted at `master`, default `music`, `sfx`, `voice`, `ui`;
   each bus has gain, mute and optional `DuckRule{ trigger_bus, amount_db, attack_s, release_s }`. Declared in the mod's audio manifest.
3. Mixer: `AudioMixerService` mixes per bus, applies smoothed gain (per-sample ramp) and ducking envelopes,
   then master. A fixed voice pool (`max_voices`, default 32) steals the lowest priority, oldest voice; `priority: u8` on play commands and cues.
4. Streaming: new crate `amigo-audio-decode` (symphonia, wav/ogg) with `AudioStream` trait (`read(&mut [f32]) -> usize`);
   short clips decode fully into memory, music streams from a decoder thread through a ring buffer into the mixer.
   Generated audio stays a second source kind behind the same voice abstraction.
5. Output stays `cpal`; mixer runs on the audio callback side with lock-free command intake replacing the `Mutex<AudioMixerState>`.

## Consequences

- Scripts keep the same commands; new fields default to current behavior (bus `sfx`, priority 0).
- The mixer rewrite touches the realtime path: needs a callback-safe design (no allocation, no mutex).
- New dependency `symphonia` (pure Rust); asset pipeline (`amigo-assets`) must expose raw bytes for audio kinds.
- Snapshot in the debug overlay (`record_audio_snapshot`) extends with voice count and bus levels.

## Alternatives

- Adopt `kira` or `rodio`: faster start, but replaces the generated-audio realtime path and our command model.
- FMOD/Wwise bindings: licensing and native toolchain cost.
- Ducking in scripts only: unreliable timing, no sample-accurate envelopes.

## Plan

1. `amigo-audio-api`: new commands, `AudioBusGraph`, `DuckRule`, priority in `AudioCue`; tests.
2. `amigo-audio-mixer`: per-bus mix, gain smoothing, voice pool and stealing, ducking envelope; tests on `AudioMixFrame`.
3. `amigo-audio-decode` (new): symphonia decode, in-memory clip and streaming reader.
4. `amigo-audio-mixer`: streamed music source, crossfade.
5. `amigo-audio-output`: lock-free command/frame handoff, pause on focus loss.
6. `amigo-assets` + rhai script bindings: audio asset kinds, `audio.play(clip, #{bus, priority})`, `audio.fade_bus`.
7. `amigo-devtools`: overlay shows voices, bus gain, ducking state.
