# Audio sources and rebuilding

The 28 CO themes are original instrumental arrangements generated with PixelLab.
`co_themes.json` records each commander's Advance Wars counterpart, the broad
instrumentation and mood brief, generation IDs, source links and repeat region.
These are new compositions; no Advance Wars recording or melody was imported.
The direction is the original handheld soundtracks' distinct musical personalities,
played with fuller instruments and stereo separation, without the old 8-bit filter.

Examples: Dusty's bright band, Grimjaw's frontier harmonica, Bandit's swinging sax,
Frost's pompous brass march, Kira's imperial percussion and Hivemind's low brass/organ.

Run `python3 tools/audio/master_music.py` to rebuild every CO theme, or pass IDs
such as `co_dusty co_grimjaw`. Requires Python 3, curl and ffmpeg. Downloads
are cached in `.sprite-work/music-20261128/`, outside shipped assets. Only each
declared repeat region is encoded into `assets/audio/music/co_*.ogg`.

Mastering uses two-pass -18 LUFS normalization, a -1.5 dBTP target, 44.1 kHz stereo
Vorbis, and a 50 ms edge taper to cover transform ringing at loop boundaries. The script decodes each OGG
and checks duration, channels, sample rate, non-silence, clipping and boundary
discontinuity. Source and output hashes plus measured levels are written to
`.sprite-work/music-20261128/audio-report.json`. Those checks establish technical
playback quality; the final musical character still needs listening/playtesting.

The game loads CO music on demand and fades between turns, keeping the outgoing
theme audible until the incoming player is ready. Live track entities
own their audio handles; finished fades release them instead of retaining every
theme visited across matches. It does not preload the entire soundtrack.
`assets/data/audio.ron` retains the stable theme IDs.

`music.py` retains the earlier procedural CO sketches for reference and still
renders army power themes, the title, intro and jingles. Its CLI cannot overwrite
the new CO files. `sfx.py` independently renders sound effects.
