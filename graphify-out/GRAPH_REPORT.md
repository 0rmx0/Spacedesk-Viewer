# Graph Report - Spacedesk-Viewer  (2026-11-30)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 923 nodes · 1694 edges · 73 communities (45 shown, 28 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 81 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `bd255372`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 16
- Community 17
- Community 18
- Community 19
- Community 20
- Community 21
- Community 22
- Community 23
- Community 24
- Community 25
- Community 26
- Community 27
- Community 28
- Community 29
- Community 30
- Community 31
- Community 32
- Community 33
- Community 34
- Community 35
- Community 36
- Community 37
- Community 38
- Community 39
- Community 40
- Community 41
- Community 42
- Community 43
- Community 44
- Community 45
- Community 46
- Community 47
- Community 48
- Community 49
- Community 50
- Community 51
- Community 52
- Community 53
- Community 54
- Community 55
- Community 56
- Community 57
- Community 58
- Community 59
- Community 60
- Community 61
- Community 62
- Community 63
- Community 64
- Community 65
- Community 66
- Community 67
- Community 68

## God Nodes (most connected - your core abstractions)
1. `TouchSwipe()` - 61 edges
2. `Renderer` - 31 edges
3. `connect_once()` - 28 edges
4. `FfmpegDecoder` - 22 edges
5. `touchMove()` - 20 edges
6. `WsError` - 20 edges
7. `AppState` - 20 edges
8. `ServerEvent` - 19 edges
9. `put_u32()` - 19 edges
10. `DecodedFrame` - 18 edges

## Surprising Connections (you probably didn't know these)
- `$a()` --indirect_call--> `r()`  [INFERRED]
  src/spacedesk.min.js → src/browserify-get-version.js
- `o()` --indirect_call--> `e()`  [INFERRED]
  src/browserify-get-version.js → src/spacedesk.min.js
- `DecodedFrame` --references--> `Rect`  [INFERRED]
  native/core/src/frame.rs → native/core/src/protocol.rs
- `server_packet()` --references--> `HeaderType`  [INFERRED]
  native/core/tests/session.rs → native/core/src/protocol.rs
- `compression_kind()` --references--> `Compression`  [EXTRACTED]
  native/core/src/decoder.rs → native/core/src/protocol.rs

## Import Cycles
- None detected.

## Communities (73 total, 28 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.05
Nodes (30): HEADER_LEN, Conn, Tcp, Ws, TcpConn, b64_encode(), find_subsequence(), OP_BINARY (+22 more)

### Community 1 - "Community 1"
Cohesion: 0.06
Nodes (25): ATLAS_COLS, build_atlas(), CELL_H, CELL_W, FIRST_CHAR, FontAtlas, Glyph, GLYPH_COUNT (+17 more)

### Community 2 - "Community 2"
Cohesion: 0.09
Nodes (56): TouchSwipe(), calculateAngle(), calculateDirection(), calculateDistance(), calculateDuration(), calculatePinchDirection(), calculatePinchZoom(), calculateTouchesDistance() (+48 more)

### Community 3 - "Community 3"
Cohesion: 0.04
Nodes (28): CLIENT_TYPE_OPTS, COMPRESSION_OPTS, FPS_OPTS, HWACCEL_OPTS, ID_CLIENT_TYPE, ID_COMPRESSION, ID_CONNECT, ID_FPS (+20 more)

### Community 4 - "Community 4"
Cohesion: 0.04
Nodes (9): DisconnectHeader(), F(), init(), M(), MouseInputHeader(), p(), sample(), TouchInputHeader() (+1 more)

### Community 5 - "Community 5"
Cohesion: 0.07
Nodes (6): ConnectionController(), DesktopController(), ImageController(), RenderItemModel(), SpacedeskController(), SpacedeskEvent()

### Community 6 - "Community 6"
Cohesion: 0.07
Nodes (4): AppController(), HelpController(), MenuController(), SettingsController()

### Community 7 - "Community 7"
Cohesion: 0.07
Nodes (27): ABSOLUTE, DEFAULT_PORT, DOWN, EXTEND_KEY, HWHEEL, KEY_UP, KVM_HEADER_LEN, LEFT_DOWN (+19 more)

### Community 8 - "Community 8"
Cohesion: 0.07
Nodes (25): COL_ACCENT, COL_ACCENT_HOT, COL_ACCENT_PRESS, COL_BG, COL_BORDER, COL_BORDER_FOCUS, COL_BORDER_SOFT, COL_BTN (+17 more)

### Community 9 - "Community 9"
Cohesion: 0.16
Nodes (18): CursorBitmapPacket, flow_control_ack(), ClientConfig, connect_once(), ConnectOutcome, run(), send_event(), ServerEvent (+10 more)

### Community 10 - "Community 10"
Cohesion: 0.13
Nodes (4): KVMBaseController(), MouseController(), Point(), TouchController()

### Community 11 - "Community 11"
Cohesion: 0.19
Nodes (13): build_packet(), handle(), read_msg(), reader(), send_msg(), main(), read_raw_packet(), read_ws_frame() (+5 more)

### Community 12 - "Community 12"
Cohesion: 0.14
Nodes (9): ActiveDecoder, Ffmpeg, Jpeg, Raw, Args, help(), main(), parse_args() (+1 more)

### Community 13 - "Community 13"
Cohesion: 0.18
Nodes (5): codec_for_compression(), CodecKind, H264, Mjpeg, FfmpegDecoder

### Community 14 - "Community 14"
Cohesion: 0.20
Nodes (7): ActiveDecoder, Ffmpeg, Jpeg, Raw, help(), Settings, settings_from_args()

### Community 15 - "Community 15"
Cohesion: 0.24
Nodes (5): AppState, draw_menu(), log_err(), main(), SessionHandle

### Community 16 - "Community 16"
Cohesion: 0.24
Nodes (17): $a(), c(), d(), e(), fb(), ga(), b(), i() (+9 more)

### Community 17 - "Community 17"
Cohesion: 0.23
Nodes (7): compression_kind(), Decoder, is_complete_jpeg(), RawDecoder, JpegDecoder, FrameBufferPacket, Rect

### Community 18 - "Community 18"
Cohesion: 0.19
Nodes (15): get_i32(), Packet, CursorBitmap, CursorPosition, Disconnect, FrameBuffer, Ping, PowerSuspendHibernate (+7 more)

### Community 19 - "Community 19"
Cohesion: 0.27
Nodes (14): get_u16(), get_u32(), identification_packet(), pseudo_rand_u32(), disconnect_packet_layout(), flow_control_ack_layout(), identification_client_resolution_mode(), identification_packet_layout() (+6 more)

### Community 20 - "Community 20"
Cohesion: 0.13
Nodes (14): HeaderType, CursorBitmap, CursorPosition, Disconnect, FlowControlAck, FrameBuffer, Identification, Keyboard (+6 more)

### Community 21 - "Community 21"
Cohesion: 0.13
Nodes (15): devDependencies, babel-plugin-transform-async-to-generator@^6.24.1, babel-preset-env@^1.7.0, babel-preset-react@^6.24.1, @electron-forge/maker-rpm@^6.0.0-beta.63, @electron-forge/maker-squirrel@^6.0.0-beta.63, electron-prebuilt-compile@^1.3.2, eslint-plugin-react@^7 (+7 more)

### Community 22 - "Community 22"
Cohesion: 0.24
Nodes (5): DecodeError, HwAccel, Auto, None, Vaapi

### Community 23 - "Community 23"
Cohesion: 0.15
Nodes (13): MouseButton, Left, Middle, Right, X, ClientCommand, Disconnect, Key (+5 more)

### Community 24 - "Community 24"
Cohesion: 0.33
Nodes (9): frame_packet(), recv_event(), server_handshake(), server_packet(), server_read_frame(), server_send_frame(), session_handshake_frames_acks_and_kvm(), session_raw_tcp_native_handshake_ping_echo_ack() (+1 more)

### Community 25 - "Community 25"
Cohesion: 0.15
Nodes (11): author, description, eslint@^8.15.0, keywords, license, main, name, productName (+3 more)

### Community 26 - "Community 26"
Cohesion: 0.17
Nodes (12): build, appId, directories, linux, mac, productName, win, output (+4 more)

### Community 27 - "Community 27"
Cohesion: 0.22
Nodes (11): aa(), ca(), fa(), ha(), na(), oa(), qa(), ra() (+3 more)

### Community 28 - "Community 28"
Cohesion: 0.27
Nodes (8): Graph(), PerfCounter(), _average(), _end(), _frame(), _set(), _start(), _tick()

### Community 29 - "Community 29"
Cohesion: 0.33
Nodes (8): bgra_to_rgb24(), DecodedFrame, nv12_to_rgb24(), PixelFormat, Bgra, Nv12, Rgba, write_ppm()

### Community 31 - "Community 31"
Cohesion: 0.22
Nodes (9): ColorType, Rgb16, Rgb24, Rgb8, Rgba32, RgbX32, Yuv420, Yuv422 (+1 more)

### Community 32 - "Community 32"
Cohesion: 0.39
Nodes (9): disconnect_packet(), keyboard_packet(), kvm_header(), mouse_absolute_packet(), mouse_button_packet(), mouse_move_packet(), mouse_wheel_packet(), put_u32() (+1 more)

### Community 33 - "Community 33"
Cohesion: 0.22
Nodes (9): scripts, build, dist, lint, make, pack, package, publish (+1 more)

### Community 34 - "Community 34"
Cohesion: 0.29
Nodes (7): r(), o(), ja(), n(), v(), ya(), za()

### Community 36 - "Community 36"
Cohesion: 0.29
Nodes (7): g(), H(), o(), s(), yb(), z(), zb()

### Community 37 - "Community 37"
Cohesion: 0.29
Nodes (7): dependencies, electron-reload@^2.0.0-alpha.1, electron-squirrel-startup@^1.0.0, fs@^0.0.1-security, electron-reload, electron-squirrel-startup, fs

### Community 38 - "Community 38"
Cohesion: 0.29
Nodes (4): electron@18.2.3, electron, { app, BrowserWindow, screen }, path

### Community 39 - "Community 39"
Cohesion: 0.38
Nodes (6): _init(), iterateKeys(), _perf(), StackGraph(), _draw(), _update()

### Community 40 - "Community 40"
Cohesion: 0.33
Nodes (5): Compression, H264, Jpeg, MjpegD2, Off

### Community 41 - "Community 41"
Cohesion: 0.40
Nodes (5): Identification, Transport, Tcp, Ws, standard_ladder()

### Community 42 - "Community 42"
Cohesion: 0.40
Nodes (5): ClientType, KvmWindows, UsbCableApple, WebBrowser, WindowsRemoteMonitor

### Community 45 - "Community 45"
Cohesion: 0.50
Nodes (3): cursor_payload_to_rgba(), CursorImage, cursor_from_packet()

### Community 46 - "Community 46"
Cohesion: 0.50
Nodes (4): config, forge, makers, packagerConfig

### Community 50 - "Community 50"
Cohesion: 0.67
Nodes (3): Mode, Menu, Video

### Community 51 - "Community 51"
Cohesion: 0.67
Nodes (3): spacedesk-cli, spacedesk-core, spacedesk-gui

## Knowledge Gaps
- **65 isolated node(s):** `Closed`, `Handshake`, `Io`, `Protocol`, `Timeout` (+60 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 354 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **28 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `r()` connect `Community 34` to `Community 16`?**
  _High betweenness centrality (0.064) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `TouchSwipe()` (e.g. with `touchCancel()` and `touchStart()`) actually correct?**
  _`TouchSwipe()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Closed`, `Handshake`, `Io` to the rest of the system?**
  _65 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.053994732221246705 - nodes in this community are weakly interconnected._
- **Why does `$a()` connect `Community 16` to `Community 34`, `Community 4`?**
  _High betweenness centrality (0.064) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `touchMove()` (e.g. with `removeListeners()` and `setTouchInProgress()`) actually correct?**
  _`touchMove()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05552617662612375 - nodes in this community are weakly interconnected._