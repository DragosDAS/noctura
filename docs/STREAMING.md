# Streaming: what we learned

Lessons from finding why films started late (November 2026). Read this before
changing the engine (`crates/torrent`), the race or the mpv setup.

## Measure first

- `scripts/measure_start.py` starts the engine's `stream` example with an empty
  cache and times two things: when the local URL appears and when mpv starts playing.
  Run it 5–10 times per variant: one swarm gives 1.4 s on one run and 7 s on the next.
- Test with public-domain or CC films only. Sintel, with magnet
  `08ada5a7a6183aae1e09d831df6748d566095a10`, is a good one. Its MP4 index sits at
  the end of the file, which is the hard case.
- To see which piece mpv waits on, run with
  `RUST_LOG=librqbit::torrent_state::streaming=debug,librqbit::torrent_state::live=debug`.
  Look for `poll pending … piece_id=N`, then `waking stream … piece_id=N` and
  `stole piece N`.
- `curl -r start-end` on the local URL times one region of the file. That is how we
  saw 600 KB at the end take 4–6 s while the middle came in under 1 s.

## librqbit facts that matter

- Without a stream, pieces come in order: the first piece, the last, then the rest.
  An open stream makes the next 32 MB after its position come first.
- Each piece goes to one peer. A slow peer can hold the piece the player needs for
  seconds. Upstream, the steal rule took the oldest piece of all. Our copy in
  `patches/librqbit` (see `patches/README.md`) moves streamed pieces to faster peers.
  It brought the median start on Sintel from ~5 s to ~3 s.
- Every open `FileStream` holds one of the session's blocking slots for as long as
  it lives. Writing pieces to disk needs a slot too.
  - With the default 8, eight waiting HTTP requests stop the download for good. We
    reproduced it: 0% with 39 peers.
  - `network.rs` sets 64 slots. Anything that opens streams must keep their number
    small and their life short (`warm.rs` gives up after 30 s).
- A stream is dropped when the HTTP client disconnects, so mpv's abandoned
  requests after a seek free their slot.

## What mpv reads before the first frame

- MP4: the `moov` index. YTS files keep it at the start (about 4 MB for a 1.6 GB
  film); others, like Sintel, keep it at the end.
- MKV from the start: only the beginning.
- MKV when resuming: the cues at the end first, then the resume position.
- So the race prefetches the last 2 MiB of each candidate, and resuming prefetches
  the area around the saved position. Without that, resuming waits for three regions
  one after another. `start_need` adds that 2 MiB tail, so a candidate is not
  "ready" with only the tail.

## Resuming a cached film after an app start

- librqbit doesn't remember between runs which pieces it has. Without that, it
  re-hashes the whole file before the player gets the address: about 2 minutes
  for 13 GB on a USB disk.
- `pieces.rs` keeps one `<infohash>.bitv` per torrent in `<cache>/.pieces`, using
  our librqbit patch (`bitv_folder.rs`).
- On the next start librqbit checks only a few random pieces. It re-hashes
  everything only if one of them doesn't match.
- The cache cleanup deletes the bitfield along with the film.
- The log has one line per stage, so a slow start shows where it waited:
  - `lista de fișiere … după`: the metadata arrived;
  - `cursa la N s`: the race, once a second;
  - `playerul cere`: the player's requests;
  - `mpv a deschis filmul` and `mpv redă`: mpv opened the film and started playing.

## Disks without sparse files (HFS+)

- HFS+, often found on external USB disks, has no sparse files. librqbit gives
  each file its full length at the start. When a partly downloaded file is closed,
  macOS writes zeros over everything that is still missing, at the disk's full
  speed: 2 GB took 17 s, and 6.5 GB took 56 s on a USB HDD. The disk is busy the
  whole time, so a film starting then can't write its pieces.
- librqbit keeps files open while a torrent is paused. It closes them only when
  the torrent leaves the session, or when the app quits.
- So the cache cleanup (`clean.rs`) deletes the files first and removes the torrent
  after. A deleted file closes at once (56 s → 1 s).
- Quitting the app still zero-fills every partly downloaded film, so on HFS+
  the process can take minutes to exit. APFS doesn't have this problem.
- The engine is dropped on its own thread, on Cmd+Q (`on_app_quit`) and when the X
  button closes the window (`on_release`). On the window's thread the window stayed
  on screen, frozen, until the zero-fill was done. Now it goes away at once.
- To check a disk, run `diskutil info <volume> | grep Personality`.

## Series episodes from add-ons

- An add-on episode is picked like a film: `pick::rank`, then the race between the
  top torrents (`noctura_episode_start.rs`). Before, it started the first version
  the add-ons listed.
- Add-ons can list dead torrents first. One CC series on Torrentio has four fake
  1080p entries (1–3 "seeders", 160 MB) above a healthy 720p season pack. The
  first-version rule hung on them forever. The ranking puts them first too, but the
  race lets the season pack win when one of the three candidates is alive. When all
  three are dead the race still waits forever: `GIVE_UP` only counts candidates that
  got their metadata.
- The person's choice for the series and the previous episode's torrent (a season
  pack) start alone, without a race (`episode_pick.rs`).
- Near 90% of an add-on episode, the next one's streams are asked and its best
  torrent is opened in the engine (`noctura_next_addon.rs`). A torrent that hasn't
  opened after 15 s is replaced by the next candidate, so only one stays open.
- At the switch, a prefetched torrent with the start buffer and the 2 MiB tail
  (`ready_episode.rs`, the race's measure) goes straight to the player. Otherwise
  the kept streams are ranked and raced, without asking the add-ons again.
- `list_only` resolves a magnet from peers even when the torrent is already in the
  session. For the next file of a playing season pack, that resolve often never
  finished: the prefetch was handed over in only 3 of 10 runs. With each magnet's
  metadata kept (PR #27) it was handed over in 5 of 5, and the next episode
  played 0.14 s after the switch instead of about 4.4 s.

## UI performance

- GPUI lays out every child on every frame. The Movies grid with ~740 cards
  stuttered until it drew only the rows near the screen (`grid.rs`,
  `grid_window.rs`).
- For lists of hundreds of items, dedupe with a `HashSet`, not a scan per item.

## HDR and Dolby Vision

- mpv draws for our window through the render API (`vo=libmpv`), which uses its
  older `gpu` renderer, not `gpu-next`/libplacebo. libmpv 0.42 has no way to pick
  `gpu-next` there.
- HDR10 is fine on the GPU path: mpv tone-maps PQ/BT.2020 to the SDR window. We
  checked it with a PQ test clip rendered through the OpenGL render API (December
  2026).
- The software fallback (`player_mpv_render.rs`) converts with zimg and does no
  tone mapping: highlights clip and BT.2020 colours are not gamut-mapped. It is only
  used when OpenGL doesn't start.
- Dolby Vision profile 5 (DV with no HDR10 base layer, common in "DV" WEB-DL
  releases) needs libplacebo's reshaping; the old renderer shows it green and purple.
  So the picker gives sources that say DV but not HDR a penalty (`pick_hdr.rs`).
  DV with HDR10 (profile 8, "DV HDR") plays as HDR10.
- On a Mac whose screen has EDR headroom (MacBook Pro with XDR, HDR monitors),
  HDR10 and HLG films are shown as real HDR (`player_hdr.rs`). mpv still uses the
  old renderer, but it no longer tone-maps to SDR: `target-trc=pq`,
  `target-prim=display-p3` and `target-peak` set to the screen's current headroom
  times 100 nits (SDR white, as in Apple's players), into half-float `CVPixelBuffer`s
  (`player_gl_target.rs`). The window turns into an EDR layer only while such a
  film plays: half floats in extended Display P3, so the interface looks the same,
  and the GPUI shader turns PQ into values above 1.0 for the highlights. The
  headroom grows after EDR is requested and changes with brightness, so it is read
  again every half second. SDR films, other screens and Windows and Linux stay as
  before, tone-mapped to SDR.
