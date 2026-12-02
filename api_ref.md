# Rust Public API Bindings

## File: `dll.rs`

### STRUCT: `DllLoader`

**Documentation:**

```
Handle to store and call any DLL you want. Used for the game.dll wrapper.
```

**Signature:**

```rust
pub struct DllLoader
```

**Location:** `dll.rs:12`

---

### FUNCTION: `load`

**Documentation:**

```
Resolve an already-loaded module by name, e.g. `Module::load("game.dll")`.
Returns `None` if the DLL is not currently loaded.
```

**Signature:**

```rust
pub fn load(name: &str) -> Option<Self>
```

**Location:** `dll.rs:19`

---

### FUNCTION: `from_raw`

**Documentation:**

```
Wrap a raw handle / base address obtained elsewhere
(manual PEB walk, `LoadLibraryA`, a debugger, etc.).
```

**Signature:**

```rust
pub const fn from_raw(handle: usize) -> Self
```

**Location:** `dll.rs:29`

---

### FUNCTION: `base`

**Documentation:**

```
The DLL's in-memory base address.
```

**Signature:**

```rust
pub const fn base(&self) -> usize
```

**Location:** `dll.rs:35`

---

### FUNCTION: `addr`

**Documentation:**

```
Absolute address of an RVA inside this module.
```

**Signature:**

```rust
pub fn addr(&self, offset: usize) -> usize
```

**Location:** `dll.rs:41`

---

### FUNCTION: `fn_at`

**Documentation:**

```
Return a typed function pointer for the function at `offset`.

# Safety
The caller must guarantee the following:
- the function exists, at all
- it has the exact function pattern it expects
- they know what it returns (or doesn't) and they will handle it appropriately
```

**Signature:**

```rust
pub unsafe fn fn_at<F>(&self, offset: usize) -> F
```

**Location:** `dll.rs:53`

---

## File: `game.rs`

### STRUCT: `GameDll`

**Documentation:** *No documentation comments found.*

**Signature:**

```rust
pub struct GameDll
```

**Location:** `game.rs:8`

---

### FUNCTION: `get`

**Documentation:**

```
Gets the GameDll handle, since its a singleton. This one is a bit different than
HellForgeApi, because it isn't guaranteed to be used. This is only for when you gotta call
a raw game function.

Panics only, and only if, game.dll somehow doesn't exist. Otherwise, it initializes the
game.dll handle if it doesn't exist, or it returns one.
```

**Signature:**

```rust
pub fn get() -> Self
```

**Location:** `game.rs:19`

---

### FUNCTION: `try_get`

**Documentation:**

```
Non-panicking variant, for startup probes or tests.
```

**Signature:**

```rust
pub fn try_get() -> Option<Self>
```

**Location:** `game.rs:25`

---

### FUNCTION: `dll_handle`

**Documentation:**

```
Access the underlying generic `dll_handle` (useful for generic helpers).
```

**Signature:**

```rust
pub const fn dll_handle(&self) -> &DllLoader
```

**Location:** `game.rs:31`

---

### FUNCTION: `base`

**Documentation:** *No documentation comments found.*

**Signature:**

```rust
pub const fn base(&self) -> usize
```

**Location:** `game.rs:36`

---

### FUNCTION: `addr`

**Documentation:**

```
Absolute address of an RVA inside `game.dll`.
```

**Signature:**

```rust
pub fn addr(&self, offset: usize) -> usize
```

**Location:** `game.rs:42`

---

### FUNCTION: `fn_at`

**Documentation:**

```
Typed function pointer for the function at `offset`.

# Safety
Exact same as [DllLoader::fn_at]
```

**Signature:**

```rust
pub unsafe fn fn_at<F>(&self, offset: usize) -> F
```

**Location:** `game.rs:51`

---

## File: `hf_api/actions.rs`

### STRUCT: `LimbState`

**Documentation:**

```
A Helldiver's limb now (`limb_state`).
```

**Signature:**

```rust
pub struct LimbState
```

**Location:** `actions.rs:12`

---

### STRUCT: `PelicanCall`

**Documentation:**

```
A transport Pelican called in (`spawn_pelican`).

It flies in from the approach point, hovers over the position and leaves
after [`hover_seconds`](Self::hover_seconds) once released (0: at once).
Host; solo for the hover.
```

**Signature:**

```rust
pub struct PelicanCall
```

**Location:** `actions.rs:37`

---

### FUNCTION: `new`

**Documentation:**

```
A call hovering over `position`.
```

**Signature:**

```rust
pub fn new(position: [f32
```

**Location:** `actions.rs:53`

---

### FUNCTION: `hover_seconds`

**Documentation:**

```
How long it hovers after release, 0 .. 120.
```

**Signature:**

```rust
pub fn hover_seconds(mut self, seconds: f32) -> Self
```

**Location:** `actions.rs:64`

---

### FUNCTION: `approach_distance`

**Documentation:**

```
How far back it starts; 0 is 250 m.
```

**Signature:**

```rust
pub fn approach_distance(mut self, metres: f32) -> Self
```

**Location:** `actions.rs:70`

---

### FUNCTION: `approach_height`

**Documentation:**

```
How high it starts; 0 is 80 m.
```

**Signature:**

```rust
pub fn approach_height(mut self, metres: f32) -> Self
```

**Location:** `actions.rs:76`

---

### FUNCTION: `facing`

**Documentation:**

```
Its heading (x, y); `[0, 0]` is from the local Helldiver towards the
position.
```

**Signature:**

```rust
pub fn facing(mut self, facing: [f32
```

**Location:** `actions.rs:83`

---

### STRUCT: `ShotRule`

**Documentation:**

```
A shot rule (`modify_shots`): this machine's player's own shots of one
projectile type, fired by the listed weapons.

Each shot is changed once, as it leaves; other weapons firing the same
projectile stay as they are. Without `HF_SHOT_MULTIPLAYER` only in a solo
game.
```

**Signature:**

```rust
pub struct ShotRule
```

**Location:** `actions.rs:107`

---

### FUNCTION: `new`

**Documentation:**

```
A rule for `projectile` with every multiplier unchanged.
```

**Signature:**

```rust
pub fn new(projectile: u32) -> Self
```

**Location:** `actions.rs:128`

---

### FUNCTION: `sources`

**Documentation:**

```
The weapons it applies to; empty means any of the player's.
```

**Signature:**

```rust
pub fn sources<I>(mut self, sources: I) -> Self where I: IntoIterator<Item = u64>,
```

**Location:** `actions.rs:142`

---

### FUNCTION: `damage`

**Documentation:**

```
Damage multiplier, 1 for unchanged.
```

**Signature:**

```rust
pub fn damage(mut self, multiplier: f32) -> Self
```

**Location:** `actions.rs:151`

---

### FUNCTION: `armor_penetration`

**Documentation:**

```
Armor-penetration multiplier, 1 for unchanged.
```

**Signature:**

```rust
pub fn armor_penetration(mut self, multiplier: f32) -> Self
```

**Location:** `actions.rs:157`

---

### FUNCTION: `speed`

**Documentation:**

```
Speed multiplier, 1 for unchanged.
```

**Signature:**

```rust
pub fn speed(mut self, multiplier: f32) -> Self
```

**Location:** `actions.rs:163`

---

### FUNCTION: `gravity`

**Documentation:**

```
Gravity multiplier, 1 for unchanged.
```

**Signature:**

```rust
pub fn gravity(mut self, multiplier: f32) -> Self
```

**Location:** `actions.rs:169`

---

### FUNCTION: `drag`

**Documentation:**

```
Drag multiplier, 1 for unchanged.
```

**Signature:**

```rust
pub fn drag(mut self, multiplier: f32) -> Self
```

**Location:** `actions.rs:175`

---

### FUNCTION: `flags`

**Documentation:**

```
`HF_SHOT_MULTIPLAYER`.
```

**Signature:**

```rust
pub fn flags(mut self, flags: u32) -> Self
```

**Location:** `actions.rs:181`

---

### STRUCT: `Homing`

**Documentation:**

```
A homing rule (`homing`): this machine's player's own shots of one
projectile type, fired by the listed weapons.
```

**Signature:**

```rust
pub struct Homing
```

**Location:** `actions.rs:224`

---

### FUNCTION: `new`

**Documentation:**

```
A homing rule for `projectile`; set its ranges before using it.
```

**Signature:**

```rust
pub fn new(projectile: u32) -> Self
```

**Location:** `actions.rs:245`

---

### FUNCTION: `sources`

**Documentation:**

```
The weapons it applies to; empty means any of the player's.
```

**Signature:**

```rust
pub fn sources<I>(mut self, sources: I) -> Self where I: IntoIterator<Item = u64>,
```

**Location:** `actions.rs:259`

---

### FUNCTION: `turn_rate`

**Documentation:**

```
Degrees a second, 1 .. 1440.
```

**Signature:**

```rust
pub fn turn_rate(mut self, degrees: f32) -> Self
```

**Location:** `actions.rs:268`

---

### FUNCTION: `cone`

**Documentation:**

```
The half-angle it looks for targets in, 1 .. 180 degrees.
```

**Signature:**

```rust
pub fn cone(mut self, degrees: f32) -> Self
```

**Location:** `actions.rs:274`

---

### FUNCTION: `range`

**Documentation:**

```
Metres, 1 .. 500.
```

**Signature:**

```rust
pub fn range(mut self, metres: f32) -> Self
```

**Location:** `actions.rs:280`

---

### FUNCTION: `arm_distance`

**Documentation:**

```
Metres flown before it steers, 0 .. 100.
```

**Signature:**

```rust
pub fn arm_distance(mut self, metres: f32) -> Self
```

**Location:** `actions.rs:286`

---

### FUNCTION: `aim_height`

**Documentation:**

```
Metres above the target's root, -5 .. 10.
```

**Signature:**

```rust
pub fn aim_height(mut self, metres: f32) -> Self
```

**Location:** `actions.rs:292`

---

### FUNCTION: `flags`

**Documentation:**

```
`HF_SHOT_MULTIPLAYER`, `HF_HOMING_*`.
```

**Signature:**

```rust
pub fn flags(mut self, flags: u32) -> Self
```

**Location:** `actions.rs:298`

---

### FUNCTION: `heal`

**Documentation:**

```
Heals the local Helldiver by `amount`, up to its maximum.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn heal(&self, amount: f32) -> u32
```

**Location:** `actions.rs:341`

---

### FUNCTION: `heal_limb`

**Documentation:**

```
Heals one of the local Helldiver's limbs in full.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn heal_limb(&self, limb: u32) -> u32
```

**Location:** `actions.rs:356`

---

### FUNCTION: `injure`

**Documentation:**

```
Damages one of the local Helldiver's limbs.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn injure(&self, limb: u32, damage: i32) -> u32
```

**Location:** `actions.rs:371`

---

### FUNCTION: `limb_state`

**Documentation:**

```
A Helldiver's limb now.

Returns `None` when the state cannot be read.
```

**Signature:**

```rust
pub fn limb_state(&self, entity: u32, limb: u32) -> Option<LimbState>
```

**Location:** `actions.rs:386`

---

### FUNCTION: `apply_status`

**Documentation:**

```
Applies a status (`HF_STATUS_*`) to an entity.

`buildup` is 0 .. 1000 (100 is a full hit). Returns `HF_ACT_*`, or 0
when refused.
```

**Signature:**

```rust
pub fn apply_status(&self, entity: u32, status: u32, buildup: f32) -> u32
```

**Location:** `actions.rs:402`

---

### FUNCTION: `add_velocity`

**Documentation:**

```
Adds to the local Helldiver's velocity (m/s, world space, Z up).

Each part is capped at 25 and the result at 50. Returns `HF_ACT_*`, or
0 when refused.
```

**Signature:**

```rust
pub fn add_velocity(&self, delta: [f32
```

**Location:** `actions.rs:418`

---

### FUNCTION: `resupply_from_pack`

**Documentation:**

```
Makes the local Helldiver use its B-1 Supply Pack on itself.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn resupply_from_pack(&self) -> u32
```

**Location:** `actions.rs:433`

---

### FUNCTION: `spawn_explosion`

**Documentation:**

```
Spawns an explosion at `position`.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn spawn_explosion(&self, explosion_type: u32, position: [f32
```

**Location:** `actions.rs:448`

---

### FUNCTION: `spawn_projectile`

**Documentation:**

```
Fires a projectile from `position` along `direction`.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn spawn_projectile( &self, projectile_type: u32, position: [f32
```

**Location:** `actions.rs:463`

---

### FUNCTION: `credit_to_player`

**Documentation:**

```
Credits an entity's kills to its owner, this machine's player.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn credit_to_player(&self, entity: u32) -> u32
```

**Location:** `actions.rs:490`

---

### FUNCTION: `freeze_mission_timer`

**Documentation:**

```
Pauses (`true`) or resumes (`false`) the mission timer.

Returns `HF_ACT_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn freeze_mission_timer(&self, frozen: bool) -> u32
```

**Location:** `actions.rs:505`

---

### FUNCTION: `spawn_pelican`

**Documentation:**

```
Calls in a transport Pelican.

Returns its entity, or `None` when the call was refused or is still
waiting (try again on the next click).
```

**Signature:**

```rust
pub fn spawn_pelican(&self, call: &PelicanCall) -> Option<u32>
```

**Location:** `actions.rs:521`

---

### FUNCTION: `modify_shots`

**Documentation:**

```
Adds a shot rule for the local player's shots of one projectile type.

Returns the rule id (1 and up), or 0 when refused.
```

**Signature:**

```rust
pub fn modify_shots(&self, rule: &ShotRule) -> u32
```

**Location:** `actions.rs:537`

---

### FUNCTION: `homing`

**Documentation:**

```
Makes the local player's shots of one projectile type home in.

Returns the rule id (1 and up), or 0 when refused.
```

**Signature:**

```rust
pub fn homing(&self, rule: &Homing) -> u32
```

**Location:** `actions.rs:553`

---

### FUNCTION: `stop_shots`

**Documentation:**

```
Ends a shot or homing rule.

Returns `true` when the rule was stopped, `false` when there was no such
rule.
```

**Signature:**

```rust
pub fn stop_shots(&self, id: u32) -> bool
```

**Location:** `actions.rs:570`

---

## File: `hf_api/callback.rs`

### FUNCTION: `as_raw`

**Documentation:**

```
The raw value the C API expects.
```

**Signature:**

```rust
pub const fn as_raw(self) -> HfEvent
```

**Location:** `callback.rs:46`

---

### FUNCTION: `from_raw`

**Documentation:**

```
Converts a raw event value into an [`Event`].
```

**Signature:**

```rust
pub const fn from_raw(raw: HfEvent) -> Self
```

**Location:** `callback.rs:59`

---

### FUNCTION: `on`

**Documentation:**

```
Registers `callback` to run when `event` occurs, at once if it already did.

The callback runs on the loader's thread, so it must be `Send`. It may run
more than once for events that can repeat (`EntitiesReady`, `ModsChanged`).
The loader revokes callbacks when the mod is unloaded; the closure itself is
owned by the loader for the rest of the session, so one registered for an
event that never fires is not reclaimed until the DLL is unloaded.

Returns [`CallbackError::TooOld`] when the loader predates the event's SDK.
```

**Signature:**

```rust
pub fn on<F>(&self, event: Event, callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi, Event) + Send + 'static,
```

**Location:** `callback.rs:170`

---

### FUNCTION: `on_game_loaded`

**Documentation:**

```
Registers a callback for [`Event::GameLoaded`].
```

**Signature:**

```rust
pub fn on_game_loaded<F>(&self, mut callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi) + Send + 'static,
```

**Location:** `callback.rs:204`

---

### FUNCTION: `on_network_ready`

**Documentation:**

```
Registers a callback for [`Event::NetworkReady`].
```

**Signature:**

```rust
pub fn on_network_ready<F>(&self, mut callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi) + Send + 'static,
```

**Location:** `callback.rs:212`

---

### FUNCTION: `on_entities_ready`

**Documentation:**

```
Registers a callback for [`Event::EntitiesReady`].
```

**Signature:**

```rust
pub fn on_entities_ready<F>(&self, mut callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi) + Send + 'static,
```

**Location:** `callback.rs:220`

---

### FUNCTION: `on_projectiles_ready`

**Documentation:**

```
Registers a callback for [`Event::ProjectilesReady`].
```

**Signature:**

```rust
pub fn on_projectiles_ready<F>(&self, mut callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi) + Send + 'static,
```

**Location:** `callback.rs:228`

---

### FUNCTION: `on_mods_changed`

**Documentation:**

```
Registers a callback for [`Event::ModsChanged`].
```

**Signature:**

```rust
pub fn on_mods_changed<F>(&self, mut callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi) + Send + 'static,
```

**Location:** `callback.rs:236`

---

### FUNCTION: `on_session_end`

**Documentation:**

```
Registers a callback for [`Event::SessionEnd`].
```

**Signature:**

```rust
pub fn on_session_end<F>(&self, mut callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi) + Send + 'static,
```

**Location:** `callback.rs:244`

---

### FUNCTION: `on`

**Documentation:**

```
Registers a callback through the globally installed API.

This is a convenience wrapper around [`HellForgeApi::on`] for callers that do
not already hold the API instance.
```

**Signature:**

```rust
pub fn on<F>(event: Event, callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi, Event) + Send + 'static,
```

**Location:** `callback.rs:256`

---

## File: `hf_api/content.rs`

### FUNCTION: `component_record`

**Documentation:**

```
The address of an entity's record of `component`, after
`HF_EVENT_ENTITIES_READY`.

Returns the record address and its stride, or `None` when the entity
owns no such record, owns several, or shares it with another entity.
```

**Signature:**

```rust
pub fn component_record(&self, component: &str, resource: u64) -> Option<(usize, u32)>
```

**Location:** `content.rs:19`

---

### FUNCTION: `add_weapon`

**Documentation:**

```
Adds a new arsenal weapon (call from `hellforge_mod_init`).

Returns the new loadout id, or 0 on failure.
```

**Signature:**

```rust
pub fn add_weapon(&self, weapon: &Weapon) -> u32
```

**Location:** `content.rs:32`

---

### FUNCTION: `weapon_entity`

**Documentation:**

```
The entity resource of a weapon any mod added, for
[`component_record`](Self::component_record); 0 if there is none.
```

**Signature:**

```rust
pub fn weapon_entity(&self, weapon: u32) -> u64
```

**Location:** `content.rs:49`

---

### FUNCTION: `add_projectile`

**Documentation:**

```
Adds a new projectile type (call from `hellforge_mod_init`).

Returns its `ProjectileType` (351 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_projectile(&self, projectile: &Projectile) -> u32
```

**Location:** `content.rs:64`

---

### FUNCTION: `projectile_row`

**Documentation:**

```
The settings row of a projectile a mod added, after
`HF_EVENT_PROJECTILES_READY`; 0 if there is none.
```

**Signature:**

```rust
pub fn projectile_row(&self, projectile_type: u32) -> usize
```

**Location:** `content.rs:81`

---

### FUNCTION: `add_explosion`

**Documentation:**

```
Adds a new explosion type (call from `hellforge_mod_init`).

Returns its type (423 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_explosion(&self, explosion: &Explosion) -> u32
```

**Location:** `content.rs:96`

---

### FUNCTION: `explosion_row`

**Documentation:**

```
The `ExplosionSettings` row of an explosion type a mod added, after
`HF_EVENT_PROJECTILES_READY`; 0 if there is none.

The row's first field is the type, and must stay.
```

**Signature:**

```rust
pub fn explosion_row(&self, explosion_type: u32) -> usize
```

**Location:** `content.rs:115`

---

### FUNCTION: `add_beam`

**Documentation:**

```
Adds a new beam type (call from `hellforge_mod_init`).

Returns its type (31 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_beam(&self, beam: &Beam) -> u32
```

**Location:** `content.rs:130`

---

### FUNCTION: `beam_row`

**Documentation:**

```
The `BeamSettings` row of a beam type a mod added, after
`HF_EVENT_PROJECTILES_READY`; 0 if there is none.

The row's first field is the type, and must stay.
```

**Signature:**

```rust
pub fn beam_row(&self, beam_type: u32) -> usize
```

**Location:** `content.rs:149`

---

### FUNCTION: `add_arc`

**Documentation:**

```
Adds a new arc type (call from `hellforge_mod_init`).

Returns its type (17 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_arc(&self, arc: &Arc) -> u32
```

**Location:** `content.rs:164`

---

### FUNCTION: `arc_row`

**Documentation:**

```
The `ArcSettings` row of an arc type a mod added, after
`HF_EVENT_PROJECTILES_READY`; 0 if there is none.

The row's first field is the type, and must stay.
```

**Signature:**

```rust
pub fn arc_row(&self, arc_type: u32) -> usize
```

**Location:** `content.rs:183`

---

### FUNCTION: `add_damage`

**Documentation:**

```
Adds a new damage type (call from `hellforge_mod_init`, before the
projectiles that deal it).

Returns its id (650 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_damage(&self, damage: &Damage) -> u32
```

**Location:** `content.rs:199`

---

### FUNCTION: `damage_row`

**Documentation:**

```
The `DamageInfo` row of a damage type a mod added, after
`HF_EVENT_PROJECTILES_READY`; 0 if there is none.
```

**Signature:**

```rust
pub fn damage_row(&self, id: u32) -> usize
```

**Location:** `content.rs:216`

---

### FUNCTION: `resource_hash`

**Documentation:**

```
The game's 64-bit resource id of a resource name.
```

**Signature:**

```rust
pub fn resource_hash(&self, name: &str) -> u64
```

**Location:** `content.rs:229`

---

### FUNCTION: `add_stratagem`

**Documentation:**

```
Adds a new stratagem (call from `hellforge_mod_init`).

Returns its `StratagemType` (150 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_stratagem(&self, stratagem: &Stratagem) -> u32
```

**Location:** `content.rs:247`

---

### FUNCTION: `stratagem_row`

**Documentation:**

```
The settings row of a stratagem a mod added, once the game has loaded
its stratagems; 0 if there is none.
```

**Signature:**

```rust
pub fn stratagem_row(&self, stratagem_type: u32) -> usize
```

**Location:** `content.rs:264`

---

### FUNCTION: `add_entity`

**Documentation:**

```
Adds a new entity (call from `hellforge_mod_init`).

Returns its resource id, or 0 on failure.
```

**Signature:**

```rust
pub fn add_entity(&self, entity: &Entity) -> u64
```

**Location:** `content.rs:279`

---

### FUNCTION: `add_behaviour`

**Documentation:**

```
Adds a new behaviour (call from `hellforge_mod_init`).

Returns its id (694 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_behaviour(&self, behaviour: &Behaviour) -> u32
```

**Location:** `content.rs:297`

---

### FUNCTION: `add_difficulty`

**Documentation:**

```
Adds difficulty level 11 (call from `hellforge_mod_init`).

Returns 11, or 0 on failure.
```

**Signature:**

```rust
pub fn add_difficulty(&self, difficulty: &Difficulty) -> u32
```

**Location:** `content.rs:313`

---

### FUNCTION: `difficulty_row`

**Documentation:**

```
The settings row of a difficulty level once HellForge has moved the
table; 0 if there is none.
```

**Signature:**

```rust
pub fn difficulty_row(&self, level: u32) -> usize
```

**Location:** `content.rs:330`

---

### FUNCTION: `add_ability`

**Documentation:**

```
Adds a new ability (call from `hellforge_mod_init`).

Returns its id (2868 and up), or 0 on failure.
```

**Signature:**

```rust
pub fn add_ability(&self, ability: &Ability) -> u32
```

**Location:** `content.rs:345`

---

### FUNCTION: `add_stratagem_category`

**Documentation:**

```
Adds a stratagem selection-screen heading (call from
`hellforge_mod_init`, before its stratagems).

Returns the category handle, or 0 on failure.
```

**Signature:**

```rust
pub fn add_stratagem_category(&self, category: &StratagemCategory) -> u32
```

**Location:** `content.rs:364`

---

### FUNCTION: `find`

**Documentation:**

```
Finds content by kind and name.

Vanilla content is named by its catalogue name; content a mod added can
be named by its identity (for example
`"skyeshade.pelican-support:pelican_gatling"`). Returns 0 when nothing
matches.
```

**Signature:**

```rust
pub fn find(&self, kind: u32, name: &str) -> u64
```

**Location:** `content.rs:385`

---

### FUNCTION: `content`

**Documentation:**

```
The `index`-th piece of content mods added.

Returns `None` past the last piece, or when the loader is too old.
```

**Signature:**

```rust
pub fn content(&self, index: u32) -> Option<Content>
```

**Location:** `content.rs:403`

---

### FUNCTION: `copy_row`

**Documentation:**

```
Replaces a settings row's bytes with another row's, live.

Returns `HF_APPLIES_NOW`, or 0 on failure.
```

**Signature:**

```rust
pub fn copy_row(&self, table: &str, row: u64, from: u64, offset: u32, size: u32) -> u32
```

**Location:** `content.rs:418`

---

## File: `hf_api/entity.rs`

### STRUCT: `Field`

**Documentation:**

```
A named field of a component record.

The component and field are checked when the mod compiles; the loader
checks the field against the layout it has for this game build and reports
one it does not know instead of writing anything.
```

**Signature:**

```rust
pub struct Field
```

**Location:** `entity.rs:26`

---

### FUNCTION: `new`

**Documentation:**

```
A field of `component` at `offset`, of `size` bytes and type `type_`.
```

**Signature:**

```rust
pub fn new( component: impl Into<String>, layout: u32, offset: u16, size: u16, type_: u32, ) -> Self
```

**Location:** `entity.rs:43`

---

### FUNCTION: `line`

**Documentation:**

```
The mod's source line, for messages.
```

**Signature:**

```rust
pub fn line(mut self, line: u32) -> Self
```

**Location:** `entity.rs:61`

---

### STRUCT: `LiveValue`

**Documentation:**

```
A field as `get_live` or `get_stat` reads it.

The base is the field without live edits and without the Local Stats mod's
change: another mod's value, else the game's own.
```

**Signature:**

```rust
pub struct LiveValue
```

**Location:** `entity.rs:184`

---

### STRUCT: `CopyField`

**Documentation:**

```
A field another entity's value is copied from, in a definition block.
```

**Signature:**

```rust
pub struct CopyField
```

**Location:** `entity.rs:205`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of `from`'s `field`.
```

**Signature:**

```rust
pub fn new(from: HfRef, field: Field) -> Self
```

**Location:** `entity.rs:214`

---

### STRUCT: `SetField`

**Documentation:**

```
A field a definition block sets.
```

**Signature:**

```rust
pub struct SetField
```

**Location:** `entity.rs:221`

---

### FUNCTION: `new`

**Documentation:**

```
A set of `field` to `value`.
```

**Signature:**

```rust
pub fn new(field: Field, value: Value) -> Self
```

**Location:** `entity.rs:230`

---

### STRUCT: `MountDef`

**Documentation:**

```
What an entity's mount carries, in a definition block.
```

**Signature:**

```rust
pub struct MountDef
```

**Location:** `entity.rs:237`

---

### FUNCTION: `new`

**Documentation:**

```
A mount in `slot`.
```

**Signature:**

```rust
pub fn new(slot: u32) -> Self
```

**Location:** `entity.rs:248`

---

### FUNCTION: `entity`

**Documentation:**

```
The entity defined by this mod that it carries.
```

**Signature:**

```rust
pub fn entity(mut self, entity: EntityDef) -> Self
```

**Location:** `entity.rs:257`

---

### FUNCTION: `resource`

**Documentation:**

```
Any entity by its id.
```

**Signature:**

```rust
pub fn resource(mut self, resource: HfRef) -> Self
```

**Location:** `entity.rs:263`

---

### STRUCT: `EntityDef`

**Documentation:**

```
A new entity as a definition block (`register_entity`).

A copy of a vanilla entity under a name of its own, with the changes its
data gets. The entity gets records of its own in every component the block
changes, and the loader applies the changes whenever the game loads its
entity data.
```

**Signature:**

```rust
pub struct EntityDef
```

**Location:** `entity.rs:301`

---

### FUNCTION: `new`

**Documentation:**

```
A definition named `name` (unique: `"my_name/my_mod/entity"`).

[`base`](Self::base) may be 0 when [`parts`](Self::parts) names every
component.
```

**Signature:**

```rust
pub fn new(name: impl Into<String>) -> Self
```

**Location:** `entity.rs:325`

---

### FUNCTION: `base`

**Documentation:**

```
The vanilla entity it copies.
```

**Signature:**

```rust
pub fn base(mut self, base: HfRef) -> Self
```

**Location:** `entity.rs:347`

---

### FUNCTION: `model_from`

**Documentation:**

```
A vanilla entity whose model it takes.
```

**Signature:**

```rust
pub fn model_from(mut self, model_from: HfRef) -> Self
```

**Location:** `entity.rs:353`

---

### FUNCTION: `unit`

**Documentation:**

```
A unit resource for its model (the mod's data provides it).
```

**Signature:**

```rust
pub fn unit(mut self, unit: impl Into<String>) -> Self
```

**Location:** `entity.rs:359`

---

### FUNCTION: `behaviour`

**Documentation:**

```
A new behaviour it runs, added once however many entities name it.
```

**Signature:**

```rust
pub fn behaviour(mut self, behaviour: Behaviour) -> Self
```

**Location:** `entity.rs:365`

---

### FUNCTION: `behaviour_id`

**Documentation:**

```
Or an existing behaviour (`HF_BEHAVIOUR_*`, `add_behaviour`'s).
```

**Signature:**

```rust
pub fn behaviour_id(mut self, behaviour_id: u32) -> Self
```

**Location:** `entity.rs:371`

---

### FUNCTION: `copy`

**Documentation:**

```
A field it takes from another entity.
```

**Signature:**

```rust
pub fn copy(mut self, copy: CopyField) -> Self
```

**Location:** `entity.rs:377`

---

### FUNCTION: `copies`

**Documentation:**

```
The fields it takes from other entities.
```

**Signature:**

```rust
pub fn copies<I>(mut self, copies: I) -> Self where I: IntoIterator<Item = CopyField>,
```

**Location:** `entity.rs:383`

---

### FUNCTION: `set`

**Documentation:**

```
A field it sets.
```

**Signature:**

```rust
pub fn set(mut self, set: SetField) -> Self
```

**Location:** `entity.rs:392`

---

### FUNCTION: `sets`

**Documentation:**

```
The fields it sets.
```

**Signature:**

```rust
pub fn sets<I>(mut self, sets: I) -> Self where I: IntoIterator<Item = SetField>,
```

**Location:** `entity.rs:398`

---

### FUNCTION: `add_tags`

**Documentation:**

```
The tags it gets (`HF_TAG_*`).
```

**Signature:**

```rust
pub fn add_tags<I>(mut self, tags: I) -> Self where I: IntoIterator<Item = u64>,
```

**Location:** `entity.rs:407`

---

### FUNCTION: `remove_tags`

**Documentation:**

```
The tags of its base it loses.
```

**Signature:**

```rust
pub fn remove_tags<I>(mut self, tags: I) -> Self where I: IntoIterator<Item = u64>,
```

**Location:** `entity.rs:416`

---

### FUNCTION: `mount`

**Documentation:**

```
What its mount carries.
```

**Signature:**

```rust
pub fn mount(mut self, mount: MountDef) -> Self
```

**Location:** `entity.rs:425`

---

### FUNCTION: `own_all`

**Documentation:**

```
Whether it gets records of its own in every component.
```

**Signature:**

```rust
pub fn own_all(mut self, own_all: bool) -> Self
```

**Location:** `entity.rs:431`

---

### FUNCTION: `title`

**Documentation:**

```
Its text.
```

**Signature:**

```rust
pub fn title(mut self, title: impl Into<String>) -> Self
```

**Location:** `entity.rs:437`

---

### FUNCTION: `designation`

**Documentation:**

```
Its designation.
```

**Signature:**

```rust
pub fn designation(mut self, designation: impl Into<String>) -> Self
```

**Location:** `entity.rs:443`

---

### FUNCTION: `description`

**Documentation:**

```
Its description.
```

**Signature:**

```rust
pub fn description(mut self, description: impl Into<String>) -> Self
```

**Location:** `entity.rs:449`

---

### FUNCTION: `parts`

**Documentation:**

```
Its components one by one, as `HfEntity::parts`.
```

**Signature:**

```rust
pub fn parts<I>(mut self, parts: I) -> Self where I: IntoIterator<Item = EntityPart>,
```

**Location:** `entity.rs:455`

---

### STRUCT: `EditDef`

**Documentation:**

```
Changes to an existing entity as a definition block (`edit_entity`).

A vanilla entity's record is changed only if no other entity shares it; an
entity a mod added gets records of its own as with [`EntityDef`].
```

**Signature:**

```rust
pub struct EditDef
```

**Location:** `entity.rs:540`

---

### FUNCTION: `new`

**Documentation:**

```
Changes to `entity`.
```

**Signature:**

```rust
pub fn new(entity: HfRef) -> Self
```

**Location:** `entity.rs:551`

---

### FUNCTION: `copy`

**Documentation:**

```
A field it takes from another entity.
```

**Signature:**

```rust
pub fn copy(mut self, copy: CopyField) -> Self
```

**Location:** `entity.rs:563`

---

### FUNCTION: `copies`

**Documentation:**

```
The fields it takes from other entities.
```

**Signature:**

```rust
pub fn copies<I>(mut self, copies: I) -> Self where I: IntoIterator<Item = CopyField>,
```

**Location:** `entity.rs:569`

---

### FUNCTION: `set`

**Documentation:**

```
A field it sets.
```

**Signature:**

```rust
pub fn set(mut self, set: SetField) -> Self
```

**Location:** `entity.rs:578`

---

### FUNCTION: `sets`

**Documentation:**

```
The fields it sets.
```

**Signature:**

```rust
pub fn sets<I>(mut self, sets: I) -> Self where I: IntoIterator<Item = SetField>,
```

**Location:** `entity.rs:584`

---

### FUNCTION: `add_tags`

**Documentation:**

```
The tags it gets (`HF_TAG_*`).
```

**Signature:**

```rust
pub fn add_tags<I>(mut self, tags: I) -> Self where I: IntoIterator<Item = u64>,
```

**Location:** `entity.rs:593`

---

### FUNCTION: `remove_tags`

**Documentation:**

```
The tags of its base it loses.
```

**Signature:**

```rust
pub fn remove_tags<I>(mut self, tags: I) -> Self where I: IntoIterator<Item = u64>,
```

**Location:** `entity.rs:602`

---

### FUNCTION: `mount`

**Documentation:**

```
What its mount carries.
```

**Signature:**

```rust
pub fn mount(mut self, mount: MountDef) -> Self
```

**Location:** `entity.rs:611`

---

### STRUCT: `Enemy`

**Documentation:**

```
A new enemy in the spawn director's rosters (`add_enemy`).

The director spawns by group: a squad asks for some of a group's enemies,
and the group's rows share the draw by their weights.
```

**Signature:**

```rust
pub struct Enemy
```

**Location:** `entity.rs:746`

---

### FUNCTION: `new`

**Documentation:**

```
A new enemy named `name` that spawns `unit`.
```

**Signature:**

```rust
pub fn new(name: impl Into<String>, unit: u64) -> Self
```

**Location:** `entity.rs:768`

---

### FUNCTION: `factions`

**Documentation:**

```
`HF_ENEMY_TERMINIDS | ...`: the rosters it joins.
```

**Signature:**

```rust
pub fn factions(mut self, factions: u32) -> Self
```

**Location:** `entity.rs:791`

---

### FUNCTION: `like`

**Documentation:**

```
A vanilla enemy whose roster rows are copied for `unit`.
```

**Signature:**

```rust
pub fn like(mut self, like: u64) -> Self
```

**Location:** `entity.rs:797`

---

### FUNCTION: `weight`

**Documentation:**

```
A multiplier on the spawn weights (0 means 1).
```

**Signature:**

```rust
pub fn weight(mut self, weight: f32) -> Self
```

**Location:** `entity.rs:803`

---

### FUNCTION: `levels`

**Documentation:**

```
The difficulty levels it spawns at, 1 to 10 (0: no bound).
```

**Signature:**

```rust
pub fn levels(mut self, lowest: u32, highest: u32) -> Self
```

**Location:** `entity.rs:809`

---

### FUNCTION: `group`

**Documentation:**

```
Its spawn group's name.
```

**Signature:**

```rust
pub fn group(mut self, group: impl Into<String>) -> Self
```

**Location:** `entity.rs:816`

---

### FUNCTION: `weights`

**Documentation:**

```
Its share of the group's draw at difficulty 1 to 10.
```

**Signature:**

```rust
pub fn weights(mut self, weights: [f32
```

**Location:** `entity.rs:822`

---

### FUNCTION: `cost`

**Documentation:**

```
What one costs a squad's budget.
```

**Signature:**

```rust
pub fn cost(mut self, cost: f32) -> Self
```

**Location:** `entity.rs:828`

---

### FUNCTION: `budget`

**Documentation:**

```
Its weight in the count of enemies alive (0 means 1).
```

**Signature:**

```rust
pub fn budget(mut self, budget: f32) -> Self
```

**Location:** `entity.rs:834`

---

### FUNCTION: `alive_cap`

**Documentation:**

```
At most this many alive at once; 0 means no cap.
```

**Signature:**

```rust
pub fn alive_cap(mut self, alive_cap: u32) -> Self
```

**Location:** `entity.rs:840`

---

### FUNCTION: `size_class`

**Documentation:**

```
0 small, 1 medium, 2 heavy, 3 the largest.
```

**Signature:**

```rust
pub fn size_class(mut self, size_class: u32) -> Self
```

**Location:** `entity.rs:846`

---

### FUNCTION: `flags`

**Documentation:**

```
`HF_ENEMY_ALWAYS_LOADED`.
```

**Signature:**

```rust
pub fn flags(mut self, flags: u32) -> Self
```

**Location:** `entity.rs:852`

---

### FUNCTION: `with_tags`

**Documentation:**

```
Director tags it spawns only while one of them is on.
```

**Signature:**

```rust
pub fn with_tags<I, S>(mut self, tags: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>,
```

**Location:** `entity.rs:858`

---

### FUNCTION: `without_tags`

**Documentation:**

```
Director tags it never spawns while one of them is on.
```

**Signature:**

```rust
pub fn without_tags<I, S>(mut self, tags: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>,
```

**Location:** `entity.rs:868`

---

### FUNCTION: `packages`

**Documentation:**

```
Packages its entity needs, loaded and held for the session.
```

**Signature:**

```rust
pub fn packages(mut self, packages: [u64
```

**Location:** `entity.rs:878`

---

### STRUCT: `EnemySwap`

**Documentation:**

```
A replacement rule (`add_enemy_swap`).

While it is on, the director spawns `replacement` where it would spawn
`unit`. Of the rules that match a spawn, the one of highest priority wins.
```

**Signature:**

```rust
pub struct EnemySwap
```

**Location:** `entity.rs:938`

---

### FUNCTION: `new`

**Documentation:**

```
A rule replacing `unit` with `replacement`, named `name`.
```

**Signature:**

```rust
pub fn new(name: impl Into<String>, unit: u64, replacement: u64) -> Self
```

**Location:** `entity.rs:953`

---

### FUNCTION: `factions`

**Documentation:**

```
The rosters it applies in (`HF_ENEMY_*`; 0: any).
```

**Signature:**

```rust
pub fn factions(mut self, factions: u32) -> Self
```

**Location:** `entity.rs:969`

---

### FUNCTION: `tag`

**Documentation:**

```
The director tag that turns it on.
```

**Signature:**

```rust
pub fn tag(mut self, tag: impl Into<String>) -> Self
```

**Location:** `entity.rs:975`

---

### FUNCTION: `levels`

**Documentation:**

```
The difficulty levels it applies at (0: 1 and 100).
```

**Signature:**

```rust
pub fn levels(mut self, lowest: u32, highest: u32) -> Self
```

**Location:** `entity.rs:981`

---

### FUNCTION: `priority`

**Documentation:**

```
Its priority; the game's rules use 0 to 9.
```

**Signature:**

```rust
pub fn priority(mut self, priority: u32) -> Self
```

**Location:** `entity.rs:988`

---

### FUNCTION: `budget`

**Documentation:**

```
The enemy budget's weight of the replacement (0: the replaced enemy's).
```

**Signature:**

```rust
pub fn budget(mut self, budget: f32) -> Self
```

**Location:** `entity.rs:994`

---

### FUNCTION: `cost`

**Documentation:**

```
A multiplier on the replaced enemy's cost (0 means 1).
```

**Signature:**

```rust
pub fn cost(mut self, cost: f32) -> Self
```

**Location:** `entity.rs:1000`

---

### STRUCT: `SquadMember`

**Documentation:**

```
A group of a squad's members.
```

**Signature:**

```rust
pub struct SquadMember
```

**Location:** `entity.rs:1044`

---

### FUNCTION: `new`

**Documentation:**

```
`count` enemies of `group`.
```

**Signature:**

```rust
pub fn new(group: impl Into<String>, count: u32) -> Self
```

**Location:** `entity.rs:1053`

---

### STRUCT: `EnemySquad`

**Documentation:**

```
A new squad (`add_enemy_squad`): a mix of spawn groups the director may
send.
```

**Signature:**

```rust
pub struct EnemySquad
```

**Location:** `entity.rs:1064`

---

### FUNCTION: `new`

**Documentation:**

```
A squad of `kind` (`HF_SQUAD_*`), named `name`.
```

**Signature:**

```rust
pub fn new(name: impl Into<String>, kind: u32) -> Self
```

**Location:** `entity.rs:1080`

---

### FUNCTION: `factions`

**Documentation:**

```
The rosters it joins; each must have every group.
```

**Signature:**

```rust
pub fn factions(mut self, factions: u32) -> Self
```

**Location:** `entity.rs:1097`

---

### FUNCTION: `levels`

**Documentation:**

```
The difficulty levels it is sent at, 1 to 10 (0: no bound).
```

**Signature:**

```rust
pub fn levels(mut self, lowest: u32, highest: u32) -> Self
```

**Location:** `entity.rs:1103`

---

### FUNCTION: `players`

**Documentation:**

```
The player counts it is sent at, 1 to 4 (0: no bound).
```

**Signature:**

```rust
pub fn players(mut self, lowest: u32, highest: u32) -> Self
```

**Location:** `entity.rs:1110`

---

### FUNCTION: `weight`

**Documentation:**

```
Its share of the draw among the squads of its kind.
```

**Signature:**

```rust
pub fn weight(mut self, weight: f32) -> Self
```

**Location:** `entity.rs:1117`

---

### FUNCTION: `cost`

**Documentation:**

```
A multiplier on its members' cost (0 means 1).
```

**Signature:**

```rust
pub fn cost(mut self, cost: f32) -> Self
```

**Location:** `entity.rs:1123`

---

### FUNCTION: `members`

**Documentation:**

```
Its members: up to 8 groups, 32 enemies in all.
```

**Signature:**

```rust
pub fn members<I>(mut self, members: I) -> Self where I: IntoIterator<Item = SquadMember>,
```

**Location:** `entity.rs:1129`

---

### FUNCTION: `with_tags`

**Documentation:**

```
Director tags it is sent only while one of them is on.
```

**Signature:**

```rust
pub fn with_tags<I, S>(mut self, tags: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>,
```

**Location:** `entity.rs:1138`

---

### FUNCTION: `register_entity`

**Documentation:**

```
Registers a new entity from its definition block (call from
`hellforge_mod_init`).

Registering the same block again returns the same entity. Returns the
entity, or 0 on failure.
```

**Signature:**

```rust
pub fn register_entity(&self, entity: &EntityDef) -> HfRef
```

**Location:** `entity.rs:1216`

---

### FUNCTION: `add_enemy`

**Documentation:**

```
Adds an enemy to the spawn director's rosters (call from
`hellforge_mod_init`).

Its rows are made once the entity data loads. Returns `true` when
added, `false` when refused.
```

**Signature:**

```rust
pub fn add_enemy(&self, enemy: &Enemy) -> bool
```

**Location:** `entity.rs:1236`

---

### FUNCTION: `add_enemy_swap`

**Documentation:**

```
Adds a replacement rule to the spawn director (call from
`hellforge_mod_init`).

Returns `true` when added, `false` when refused.
```

**Signature:**

```rust
pub fn add_enemy_swap(&self, swap: &EnemySwap) -> bool
```

**Location:** `entity.rs:1255`

---

### FUNCTION: `add_enemy_squad`

**Documentation:**

```
Adds a squad to the spawn director (call from `hellforge_mod_init`).

Its rows are made with the enemies'. Returns `true` when added,
`false` when refused.
```

**Signature:**

```rust
pub fn add_enemy_squad(&self, squad: &EnemySquad) -> bool
```

**Location:** `entity.rs:1274`

---

### FUNCTION: `copy_field`

**Documentation:**

```
Queues a deferred copy of `field` from `from` onto `entity`.

Returns `true` when queued, `false` when refused.
```

**Signature:**

```rust
pub fn copy_field(&self, entity: HfRef, from: HfRef, field: &Field) -> bool
```

**Location:** `entity.rs:1292`

---

### FUNCTION: `set_field`

**Documentation:**

```
Queues a deferred set of `field` on `entity`.

Returns `true` when queued, `false` when refused.
```

**Signature:**

```rust
pub fn set_field(&self, entity: HfRef, field: &Field, value: Value) -> bool
```

**Location:** `entity.rs:1310`

---

### FUNCTION: `set_tag`

**Documentation:**

```
Queues a deferred change to `entity`'s tags.

Returns `true` when queued, `false` when refused.
```

**Signature:**

```rust
pub fn set_tag(&self, entity: HfRef, tag: u64, present: bool) -> bool
```

**Location:** `entity.rs:1329`

---

### FUNCTION: `mount`

**Documentation:**

```
Queues a deferred mount of `carried` in `entity`'s `slot`.

Returns `true` when queued, `false` when refused.
```

**Signature:**

```rust
pub fn mount(&self, entity: HfRef, slot: u32, carried: HfRef) -> bool
```

**Location:** `entity.rs:1344`

---

### FUNCTION: `record`

**Documentation:**

```
An entity's own record of `component`, checked against the layout the
mod was built with.

Returns `None` when the entity does not own the record, the layout is
unknown, or the loader is too old. Reading or writing the returned
pointer is the caller's responsibility.
```

**Signature:**

```rust
pub fn record( &self, entity: HfRef, component: &str, layout: u32, size: u32, ) -> Option<*mut std::ffi::c_void>
```

**Location:** `entity.rs:1362`

---

### FUNCTION: `edit_entity`

**Documentation:**

```
Changes an existing entity from a definition block.

Returns `true` when queued, `false` when refused.
```

**Signature:**

```rust
pub fn edit_entity(&self, edit: &EditDef) -> bool
```

**Location:** `entity.rs:1384`

---

### FUNCTION: `set_live`

**Documentation:**

```
Changes a field in the running game, kept for the rest of the session.

`value` is `None` to undo this mod's live edit (or, with
`HF_LIVE_BASE`, to restore the field's base value). Returns
`HF_APPLIES_*`, or 0 when refused.
```

**Signature:**

```rust
pub fn set_live(&self, target: HfRef, field: &Field, value: Option<Value>, flags: u32) -> u32
```

**Location:** `entity.rs:1404`

---

### FUNCTION: `get_live`

**Documentation:**

```
Reads a field of the running game, found the way
[`set_live`](Self::set_live) finds it.

Returns the value now and its base, or `None` when it cannot be read.
```

**Signature:**

```rust
pub fn get_live(&self, target: HfRef, field: &Field) -> Option<LiveValue>
```

**Location:** `entity.rs:1427`

---

## File: `hf_api/hook.rs`

### FUNCTION: `hook`

**Documentation:**

```
Detours the function at `target` to `detour`.

`original` receives a pointer that calls the next hook in the chain (or
the function's own code). Hooks stay for the session. This is
[`hook_ex`](Self::hook_ex) with priority 0.

# Safety
`detour` must be a valid function pointer with the target's calling
convention and signature. `original`, when non-null, must point to
storage the loader may write a function pointer into. Hooking the wrong
address, or using a mismatched signature, is undefined behaviour.
```

**Signature:**

```rust
pub unsafe fn hook( &self, target: usize, detour: *mut c_void, original: *mut *mut c_void, ) -> bool
```

**Location:** `hook.rs:20`

---

### FUNCTION: `hook_ex`

**Documentation:**

```
Like [`hook`](Self::hook), with a chain priority.

Mods' hooks run first, highest priority first; HellForge's own hooks run
last, nearest the game's code.

# Safety
See [`hook`](Self::hook).
```

**Signature:**

```rust
pub unsafe fn hook_ex( &self, target: usize, detour: *mut c_void, original: *mut *mut c_void, priority: i32, ) -> bool
```

**Location:** `hook.rs:40`

---

### FUNCTION: `unhook`

**Documentation:**

```
Removes this mod's hook of `target` from its chain.

Returns `true` when a hook was removed, `false` when this mod had no hook
there (or the loader is too old).
```

**Signature:**

```rust
pub fn unhook(&self, target: usize) -> bool
```

**Location:** `hook.rs:62`

---

### FUNCTION: `function`

**Documentation:**

```
The address of a game function named in `mappings/functions.json`.

Returns 0 when the name is not mapped, the game build is not the
reviewed one, the code is not loaded yet, or the code differs.
```

**Signature:**

```rust
pub fn function(&self, name: &str) -> usize
```

**Location:** `hook.rs:78`

---

### FUNCTION: `hook_function`

**Documentation:**

```
Hooks a game function by its mapped name.

Returns `true` when the hook is in, or will be installed once the game's
code is decoded and verified.

# Safety
See [`hook`](Self::hook).
```

**Signature:**

```rust
pub unsafe fn hook_function( &self, name: &str, detour: *mut c_void, original: *mut *mut c_void, priority: i32, ) -> bool
```

**Location:** `hook.rs:100`

---

### FUNCTION: `global`

**Documentation:**

```
The address of a game global's cell, named in `mappings/globals.json`.

The cell usually holds a pointer to the game object. Returns 0 when the
name is not mapped, the build is not the reviewed one, the code is not
loaded yet, or its witness does not match.
```

**Signature:**

```rust
pub fn global(&self, name: &str) -> usize
```

**Location:** `hook.rs:126`

---

## File: `hf_api/listeners.rs`

### FUNCTION: `from_raw`

**Documentation:**

```
Converts the raw `HF_ON_*` value.
```

**Signature:**

```rust
pub const fn from_raw(raw: u32) -> Self
```

**Location:** `listeners.rs:65`

---

### FUNCTION: `as_raw`

**Documentation:**

```
The raw `HF_ON_*` value.
```

**Signature:**

```rust
pub const fn as_raw(self) -> u32
```

**Location:** `listeners.rs:89`

---

### STRUCT: `EventInfo`

**Documentation:**

```
An event's common header, as the listener sees it.
```

**Signature:**

```rust
pub struct EventInfo
```

**Location:** `listeners.rs:154`

---

### STRUCT: `StateEvent`

**Documentation:**

```
`HF_ON_STATE`, `HF_ON_MISSION_START`, `HF_ON_MISSION_END`.
```

**Signature:**

```rust
pub struct StateEvent
```

**Location:** `listeners.rs:181`

---

### STRUCT: `PlayerEvent`

**Documentation:**

```
`HF_ON_PLAYER_SPAWN`, `HF_ON_PLAYER_DOWN`.
```

**Signature:**

```rust
pub struct PlayerEvent
```

**Location:** `listeners.rs:191`

---

### STRUCT: `DamageEvent`

**Documentation:**

```
`HF_ON_DAMAGE`: damage this machine's game applies.
```

**Signature:**

```rust
pub struct DamageEvent
```

**Location:** `listeners.rs:203`

---

### STRUCT: `StratagemEvent`

**Documentation:**

```
`HF_ON_STRATAGEM`: a stratagem's beacon activates.
```

**Signature:**

```rust
pub struct StratagemEvent
```

**Location:** `listeners.rs:224`

---

### STRUCT: `KillEvent`

**Documentation:**

```
`HF_ON_KILL`: something was killed.
```

**Signature:**

```rust
pub struct KillEvent
```

**Location:** `listeners.rs:236`

---

### STRUCT: `SpawnEvent`

**Documentation:**

```
`HF_ON_SPAWN`: an entity was spawned.
```

**Signature:**

```rust
pub struct SpawnEvent
```

**Location:** `listeners.rs:250`

---

### STRUCT: `HealEvent`

**Documentation:**

```
`HF_ON_HEAL`: a Helldiver's health went up.
```

**Signature:**

```rust
pub struct HealEvent
```

**Location:** `listeners.rs:264`

---

### STRUCT: `StatSource`

**Documentation:**

```
One source of a stat's growth (`HF_STAT_SOURCES`).
```

**Signature:**

```rust
pub struct StatSource
```

**Location:** `listeners.rs:282`

---

### STRUCT: `StatEvent`

**Documentation:**

```
`HF_ON_STAT`: the local player's mission stats grew.
```

**Signature:**

```rust
pub struct StatEvent
```

**Location:** `listeners.rs:290`

---

### STRUCT: `WeaponEvent`

**Documentation:**

```
`HF_ON_WEAPON`: what the local player's Helldiver holds changed.
```

**Signature:**

```rust
pub struct WeaponEvent
```

**Location:** `listeners.rs:310`

---

### STRUCT: `ExplosionEvent`

**Documentation:**

```
`HF_ON_EXPLOSION`: an explosion was requested.
```

**Signature:**

```rust
pub struct ExplosionEvent
```

**Location:** `listeners.rs:328`

---

### STRUCT: `BugholeEvent`

**Documentation:**

```
`HF_ON_BUGHOLE`: a bug hole was closed.
```

**Signature:**

```rust
pub struct BugholeEvent
```

**Location:** `listeners.rs:343`

---

### STRUCT: `DamagePreEvent`

**Documentation:**

```
`HF_ON_DAMAGE_PRE`: damage about to apply, which the listener may change.

Set [`DamagePreEvent::damage`]'s `amount` (before armour and multipliers;
-1 kills) or [`DamagePreEvent::cancel`] to change the game's damage.
```

**Signature:**

```rust
pub struct DamagePreEvent
```

**Location:** `listeners.rs:364`

---

### FUNCTION: `on_game_thread`

**Documentation:**

```
Calls `callback` every game update on the game thread.

The callback runs before the game's own update, every frame: keep it
short. It is `Send` because the game thread is not the registering
thread, and it stays registered for the session (the API has no
unregister call), so a closure that never runs is not reclaimed until
the DLL is unloaded.
```

**Signature:**

```rust
pub fn on_game_thread<F>(&self, callback: F) -> Result<(), CallbackError> where F: FnMut(&HellForgeApi, f32) + Send + 'static,
```

**Location:** `listeners.rs:892`

---

### FUNCTION: `subscribe`

**Documentation:**

```
Listens to one kind of game event (`HF_ON_*`).

`listener` receives an `HfEventInfo` whose real layout is the event
kind's struct (for example `HfStateEvent`); `user` is passed back
unchanged. Returns `true` when the listener was registered.

# Safety
`listener`, when called, must treat its event pointer as the layout of
`kind` and must not keep it after returning. `user` must remain valid
for the session, or be null.

Prefer the typed `on_*` methods, which decode the event for you.
```

**Signature:**

```rust
pub unsafe fn subscribe( &self, kind: EventKind, listener: HfListener, user: *mut c_void, priority: i32, ) -> bool
```

**Location:** `listeners.rs:929`

---

### FUNCTION: `on_state`

**Documentation:**

```
Calls `callback` when the game's state changes (`HF_ON_STATE`).

Listeners run on the game thread, highest priority first (equal
priorities in subscription order). Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_state<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &StateEvent) + Send + 'static,
```

**Location:** `listeners.rs:951`

---

### FUNCTION: `on_mission_start`

**Documentation:**

```
Calls `callback` when the game enters a mission (`HF_ON_MISSION_START`).

The event's `to` is the mission state. Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_mission_start<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &StateEvent) + Send + 'static,
```

**Location:** `listeners.rs:961`

---

### FUNCTION: `on_mission_end`

**Documentation:**

```
Calls `callback` when the game leaves a mission (`HF_ON_MISSION_END`).

The event's `to` is where it went. Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_mission_end<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &StateEvent) + Send + 'static,
```

**Location:** `listeners.rs:971`

---

### FUNCTION: `on_player_spawn`

**Documentation:**

```
Calls `callback` when a player is on the ground (`HF_ON_PLAYER_SPAWN`).

That is a drop-in or a reinforcement. Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_player_spawn<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &PlayerEvent) + Send + 'static,
```

**Location:** `listeners.rs:981`

---

### FUNCTION: `on_player_down`

**Documentation:**

```
Calls `callback` when a player is down (`HF_ON_PLAYER_DOWN`).

The player died and waits to be reinforced. Returns `true` when
registered.
```

**Signature:**

```rust
pub fn on_player_down<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &PlayerEvent) + Send + 'static,
```

**Location:** `listeners.rs:992`

---

### FUNCTION: `on_damage`

**Documentation:**

```
Calls `callback` for damage this machine's game applies (`HF_ON_DAMAGE`).

The damage is seen before armour and multipliers. Returns `true` when
registered.
```

**Signature:**

```rust
pub fn on_damage<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &DamageEvent) + Send + 'static,
```

**Location:** `listeners.rs:1003`

---

### FUNCTION: `on_damage_pre`

**Documentation:**

```
Calls `callback` for damage about to apply (`HF_ON_DAMAGE_PRE`).

The listener may set [`DamagePreEvent::damage`]'s `amount` (before
armour and multipliers; -1 kills) or [`DamagePreEvent::cancel`].
Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_damage_pre<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &mut DamagePreEvent) + Send + 'static,
```

**Location:** `listeners.rs:1015`

---

### FUNCTION: `on_stratagem`

**Documentation:**

```
Calls `callback` when a stratagem's beacon activates (`HF_ON_STRATAGEM`).

Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_stratagem<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &StratagemEvent) + Send + 'static,
```

**Location:** `listeners.rs:1043`

---

### FUNCTION: `on_kill`

**Documentation:**

```
Calls `callback` when something is killed (`HF_ON_KILL`).

Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_kill<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &KillEvent) + Send + 'static,
```

**Location:** `listeners.rs:1053`

---

### FUNCTION: `on_spawn`

**Documentation:**

```
Calls `callback` when an entity is spawned (`HF_ON_SPAWN`).

The event includes remote spawns. Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_spawn<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &SpawnEvent) + Send + 'static,
```

**Location:** `listeners.rs:1063`

---

### FUNCTION: `on_heal`

**Documentation:**

```
Calls `callback` when a Helldiver's health goes up (`HF_ON_HEAL`).

Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_heal<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &HealEvent) + Send + 'static,
```

**Location:** `listeners.rs:1073`

---

### FUNCTION: `on_stat`

**Documentation:**

```
Calls `callback` when the local player's mission stats grow (`HF_ON_STAT`).

Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_stat<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &StatEvent) + Send + 'static,
```

**Location:** `listeners.rs:1083`

---

### FUNCTION: `on_weapon`

**Documentation:**

```
Calls `callback` when what the local Helldiver holds changes
(`HF_ON_WEAPON`).

Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_weapon<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &WeaponEvent) + Send + 'static,
```

**Location:** `listeners.rs:1094`

---

### FUNCTION: `on_explosion`

**Documentation:**

```
Calls `callback` for an explosion request (`HF_ON_EXPLOSION`).

Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_explosion<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &ExplosionEvent) + Send + 'static,
```

**Location:** `listeners.rs:1104`

---

### FUNCTION: `on_bughole`

**Documentation:**

```
Calls `callback` when a bug hole closes (`HF_ON_BUGHOLE`).

Returns `true` when registered.
```

**Signature:**

```rust
pub fn on_bughole<F>(&self, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &BugholeEvent) + Send + 'static,
```

**Location:** `listeners.rs:1114`

---

## File: `hf_api/log.rs`

### FUNCTION: `log`

**Documentation:**

```
Writes `msg` to the mod's own log in the session folder.

A `%` in the message is logged as text, not read as a format directive.
```

**Signature:**

```rust
pub fn log(&self, msg: &str)
```

**Location:** `log.rs:13`

---

### FUNCTION: `log_fmt`

**Documentation:**

```
Writes an already-formatted `msg` to the mod's log.

This is [`log`](Self::log); the name marks a message built with `format!`.
```

**Signature:**

```rust
pub fn log_fmt(&self, msg: &str)
```

**Location:** `log.rs:20`

---

### FUNCTION: `get_build`

**Documentation:**

```
The supported game build (`"25480438"`), or `""` when unknown.
```

**Signature:**

```rust
pub fn get_build(&self) -> String
```

**Location:** `log.rs:41`

---

### FUNCTION: `mod_id`

**Documentation:**

```
The mod's own id (UTF-8), or `""` when it is not known.
```

**Signature:**

```rust
pub fn mod_id(&self) -> String
```

**Location:** `log.rs:57`

---

### FUNCTION: `mod_folder`

**Documentation:**

```
The mod's own folder (UTF-8), or `""` when it is not known.
```

**Signature:**

```rust
pub fn mod_folder(&self) -> String
```

**Location:** `log.rs:66`

---

### FUNCTION: `last_log`

**Documentation:**

```
The mod's last log line, which often says why the call that just
returned 0 was refused.
```

**Signature:**

```rust
pub fn last_log(&self) -> String
```

**Location:** `log.rs:76`

---

### FUNCTION: `logs_folder`

**Documentation:**

```
The session's logs folder (UTF-8: `modloader.log` and every
`mod-<id>.log`), or `""` when it is not known.
```

**Signature:**

```rust
pub fn logs_folder(&self) -> String
```

**Location:** `log.rs:90`

---

## File: `hf_api/mem.rs`

### FUNCTION: `module_base`

**Documentation:**

```
A loaded module's base address, or 0 when it is not loaded.
```

**Signature:**

```rust
pub fn module_base(&self, module: &str) -> usize
```

**Location:** `mem.rs:10`

---

### FUNCTION: `module_base_with_size`

**Documentation:**

```
A loaded module's base address and image size, or `None`.
```

**Signature:**

```rust
pub fn module_base_with_size(&self, module: &str) -> Option<(usize, usize)>
```

**Location:** `mem.rs:16`

---

### FUNCTION: `read`

**Documentation:**

```
Reads `buffer.len()` bytes from `address`.

Returns `true` on success.
```

**Signature:**

```rust
pub fn read(&self, address: usize, buffer: &mut [u8]) -> bool
```

**Location:** `mem.rs:29`

---

### FUNCTION: `write`

**Documentation:**

```
# Safety

You need to know where are you writing and what you're doing
```

**Signature:**

```rust
pub unsafe fn write(&self, address: usize, data: &[u8]) -> bool
```

**Location:** `mem.rs:41`

---

### FUNCTION: `write_u32_if`

**Documentation:**

```
# Safety

You need to know where are you writing and what you're doing
```

**Signature:**

```rust
pub unsafe fn write_u32_if(&self, address: usize, expect: u32, value: u32) -> bool
```

**Location:** `mem.rs:53`

---

### FUNCTION: `read_u32`

**Documentation:**

```
Reads a u32 value from memory address.
```

**Signature:**

```rust
pub fn read_u32(&self, addr: usize) -> Option<u32>
```

**Location:** `mem.rs:62`

---

### FUNCTION: `read_u64`

**Documentation:**

```
Reads a u64 value from memory address.
```

**Signature:**

```rust
pub fn read_u64(&self, addr: usize) -> Option<u64>
```

**Location:** `mem.rs:71`

---

### FUNCTION: `find_pattern`

**Documentation:**

```
Finds the first match of an IDA-style byte pattern in a loaded module.

The pattern reads the code as it is now, so a function another mod
hooked starts with a jump. Use [`code_matches`](Self::code_matches) to
check a function before hooking it.
```

**Signature:**

```rust
pub fn find_pattern(&self, module: &str, pattern: &str) -> usize
```

**Location:** `mem.rs:84`

---

### FUNCTION: `code_matches`

**Documentation:**

```
Whether the bytes at `address` matched `pattern` before any hook
HellForge placed.

This is the check to make before hooking a function: another mod's hook
does not fail it, where `find_pattern` and `read` would see the jump.
```

**Signature:**

```rust
pub fn code_matches(&self, address: usize, pattern: &str) -> bool
```

**Location:** `mem.rs:103`

---

### FUNCTION: `read_code`

**Documentation:**

```
Reads memory the way [`code_matches`](Self::code_matches) sees it: with
any hook HellForge placed seen through.

Returns `true` on success.
```

**Signature:**

```rust
pub fn read_code(&self, address: usize, buffer: &mut [u8]) -> bool
```

**Location:** `mem.rs:122`

---

## File: `hf_api/mod.rs`

### FUNCTION: `__register_entry`

**Documentation:**

```
Stores the mod's entry point. `#[hf_entry]`-generated initializers call
this while the DLL is loading, before the loader calls
[`hellforge_mod_init`].
```

**Signature:**

```rust
pub fn __register_entry(entry: HfEntryFn)
```

**Location:** `mod.rs:36`

---

### STRUCT: `HfModPtr`

**Documentation:**

```
The opaque `HfMod*` the C API expects on every call.
```

**Signature:**

```rust
pub struct HfModPtr(*mut HfMod)
```

**Location:** `mod.rs:69`

---

### FUNCTION: `new`

**Documentation:**

```
# Safety
That pointer probably should exist
```

**Signature:**

```rust
pub unsafe fn new(ptr: *mut HfMod) -> HfModPtr
```

**Location:** `mod.rs:78`

---

### FUNCTION: `ptr`

**Documentation:** *No documentation comments found.*

**Signature:**

```rust
pub fn ptr(&self) -> *const HfMod
```

**Location:** `mod.rs:82`

---

### STRUCT: `HfApiPtr`

**Documentation:**

```
The loader's `HfApi` function table.
```

**Signature:**

```rust
pub struct HfApiPtr(*const HfApi)
```

**Location:** `mod.rs:89`

---

### FUNCTION: `new`

**Documentation:**

```
# Safety
That pointer also, preferrably, should exist
```

**Signature:**

```rust
pub unsafe fn new(ptr: *const HfApi) -> HfApiPtr
```

**Location:** `mod.rs:98`

---

### FUNCTION: `ptr`

**Documentation:** *No documentation comments found.*

**Signature:**

```rust
pub fn ptr(&self) -> *const HfApi
```

**Location:** `mod.rs:102`

---

### STRUCT: `HellForgeApi`

**Documentation:**

```
The installed HellForge API: the SDK version, the loader's table, and the
mod handle every call needs.
```

**Signature:**

```rust
pub struct HellForgeApi
```

**Location:** `mod.rs:110`

---

### FUNCTION: `version`

**Documentation:**

```
The SDK version the loader was built against.
```

**Signature:**

```rust
pub fn version(&self) -> u32
```

**Location:** `mod.rs:131`

---

### FUNCTION: `api_size`

**Documentation:**

```
The loader's `sizeof(HfApi)`, which grows as functions are added.
```

**Signature:**

```rust
pub fn api_size(&self) -> u32
```

**Location:** `mod.rs:136`

---

## File: `hf_api/multiplayer.rs`

### STRUCT: `SyncState`

**Documentation:**

```
The current mod-sync offer (`sync_state`).
```

**Signature:**

```rust
pub struct SyncState
```

**Location:** `multiplayer.rs:16`

---

### STRUCT: `SyncMod`

**Documentation:**

```
One mod of an offer (`sync_mod`): what happens to it.
```

**Signature:**

```rust
pub struct SyncMod
```

**Location:** `multiplayer.rs:52`

---

### STRUCT: `BrowseState`

**Documentation:**

```
The lobby browser's state (`browse_state`).
```

**Signature:**

```rust
pub struct BrowseState
```

**Location:** `multiplayer.rs:88`

---

### STRUCT: `BrowseLobby`

**Documentation:**

```
One lobby of the browser's list (`browse_lobby`): what joining it would
take.
```

**Signature:**

```rust
pub struct BrowseLobby
```

**Location:** `multiplayer.rs:122`

---

### FUNCTION: `sync_state`

**Documentation:**

```
The current mod-sync offer.

Returns `None` when there is no offer (solo, or no backend connected).
```

**Signature:**

```rust
pub fn sync_state(&self) -> Option<SyncState>
```

**Location:** `multiplayer.rs:178`

---

### FUNCTION: `sync_mod`

**Documentation:**

```
The `index`-th mod of the current sync offer.

Returns `None` past the last mod.
```

**Signature:**

```rust
pub fn sync_mod(&self, index: u32) -> Option<SyncMod>
```

**Location:** `multiplayer.rs:193`

---

### FUNCTION: `sync_answer`

**Documentation:**

```
Sends the player's answer to a sync offer.

`mod_id` names the mod for `HF_SYNC_BLOCK`, `HF_SYNC_TRUST` and
`HF_SYNC_OPEN`; pass `None` for the other answers.

Returns `true` when the answer was sent.
```

**Signature:**

```rust
pub fn sync_answer(&self, version: u32, answer: u32, mod_id: Option<&str>) -> bool
```

**Location:** `multiplayer.rs:212`

---

### FUNCTION: `browse_state`

**Documentation:**

```
The lobby browser's state.

Returns `None` only when the loader does not expose the browser. With
no backend connected the state is still filled (`HF_BROWSE_NONE`).
```

**Signature:**

```rust
pub fn browse_state(&self) -> Option<BrowseState>
```

**Location:** `multiplayer.rs:239`

---

### FUNCTION: `browse_lobby`

**Documentation:**

```
The `index`-th lobby of the browser's list.

Returns `None` past the last lobby.
```

**Signature:**

```rust
pub fn browse_lobby(&self, index: u32) -> Option<BrowseLobby>
```

**Location:** `multiplayer.rs:255`

---

### FUNCTION: `browse_ask`

**Documentation:**

```
Asks the backend for a new list, or to join a lobby.

`lobby_id` is used by `HF_BROWSE_JOIN` and is `None` for the other asks.

Returns `true` when the ask was sent.
```

**Signature:**

```rust
pub fn browse_ask(&self, ask: u32, lobby_id: Option<&str>) -> bool
```

**Location:** `multiplayer.rs:273`

---

## File: `hf_api/network.rs`

### STRUCT: `FieldType`

**Documentation:**

```
A network field type (`network_field_type`).

`kind` 1 is an integer of `bits` bits starting at `min` (range
`min .. min + 2^bits - 1`).
```

**Signature:**

```rust
pub struct FieldType
```

**Location:** `network.rs:13`

---

### FUNCTION: `network_field_type`

**Documentation:**

```
Looks up a network field's type by name (after `HF_EVENT_NETWORK_READY`).

Returns `None` when the field is unknown or the loader is too old.
```

**Signature:**

```rust
pub fn network_field_type(&self, name: &str) -> Option<FieldType>
```

**Location:** `network.rs:44`

---

### FUNCTION: `set_network_field_bits`

**Documentation:**

```
Widens an integer network field to `bits`, if it is exactly `expect`.

Returns `true` when the type was widened (or already was); `false` when
it was left alone or the field is unknown.
```

**Signature:**

```rust
pub fn set_network_field_bits(&self, name: &str, expect: FieldType, bits: i32) -> bool
```

**Location:** `network.rs:58`

---

### FUNCTION: `is_authority`

**Documentation:**

```
Whether this machine simulates `entity`.

`None` means there is no such entity; the loader is too old returns
`Some(false)`.
```

**Signature:**

```rust
pub fn is_authority(&self, entity: u32) -> Option<bool>
```

**Location:** `network.rs:73`

---

### FUNCTION: `entity_of_network`

**Documentation:**

```
The entity a network id names on this machine now.

Returns `None` when the id names no entity, or the loader is too old.
```

**Signature:**

```rust
pub fn entity_of_network(&self, network: u32) -> Option<u32>
```

**Location:** `network.rs:90`

---

## File: `hf_api/session.rs`

### STRUCT: `Passives`

**Documentation:**

```
The local player's armor passives (`get_passives`).
```

**Signature:**

```rust
pub struct Passives
```

**Location:** `session.rs:15`

---

### STRUCT: `Session`

**Documentation:**

```
The session as co-op sees it (`session`).
```

**Signature:**

```rust
pub struct Session
```

**Location:** `session.rs:54`

---

### STRUCT: `ModInfo`

**Documentation:**

```
A mod of the session (`mods`).
```

**Signature:**

```rust
pub struct ModInfo
```

**Location:** `session.rs:75`

---

### STRUCT: `Notice`

**Documentation:**

```
HellForge's latest message for the player (`notice`).
```

**Signature:**

```rust
pub struct Notice
```

**Location:** `session.rs:102`

---

### STRUCT: `Region`

**Documentation:**

```
Where each region of the map generator's block lies, and the elements it
holds.
```

**Signature:**

```rust
pub struct Region
```

**Location:** `session.rs:127`

---

### STRUCT: `GenerationCapacity`

**Documentation:**

```
Room in the map generator's arrays (`generation_capacity`).

A field left 0 keeps HellForge's size. [`block_bytes`](Self::block_bytes),
[`moved`](Self::moved) and [`regions`](Self::regions) are filled in by the
call.
```

**Signature:**

```rust
pub struct GenerationCapacity
```

**Location:** `session.rs:140`

---

### FUNCTION: `new`

**Documentation:**

```
Capacities that keep HellForge's sizes.
```

**Signature:**

```rust
pub fn new() -> Self
```

**Location:** `session.rs:171`

---

### FUNCTION: `locations`

**Documentation:**

```
Everything placed on the map.
```

**Signature:**

```rust
pub fn locations(mut self, count: u32) -> Self
```

**Location:** `session.rs:190`

---

### FUNCTION: `minimap_proxies`

**Documentation:**

```
The minimap's shapes.
```

**Signature:**

```rust
pub fn minimap_proxies(mut self, count: u32) -> Self
```

**Location:** `session.rs:196`

---

### FUNCTION: `mission_stamps`

**Documentation:**

```
The objectives' candidate stamps.
```

**Signature:**

```rust
pub fn mission_stamps(mut self, count: u32) -> Self
```

**Location:** `session.rs:202`

---

### FUNCTION: `places`

**Documentation:**

```
Objective and extraction placement attempts.
```

**Signature:**

```rust
pub fn places(mut self, count: u32) -> Self
```

**Location:** `session.rs:208`

---

### FUNCTION: `place_set`

**Documentation:**

```
The placement attempts' set.
```

**Signature:**

```rust
pub fn place_set(mut self, count: u32) -> Self
```

**Location:** `session.rs:214`

---

### FUNCTION: `important_locations`

**Documentation:**

```
Important locations.
```

**Signature:**

```rust
pub fn important_locations(mut self, count: u32) -> Self
```

**Location:** `session.rs:220`

---

### FUNCTION: `linked_locations`

**Documentation:**

```
Linked locations.
```

**Signature:**

```rust
pub fn linked_locations(mut self, count: u32) -> Self
```

**Location:** `session.rs:226`

---

### FUNCTION: `route_nodes`

**Documentation:**

```
Route nodes.
```

**Signature:**

```rust
pub fn route_nodes(mut self, count: u32) -> Self
```

**Location:** `session.rs:232`

---

### FUNCTION: `route_edges`

**Documentation:**

```
Route edges.
```

**Signature:**

```rust
pub fn route_edges(mut self, count: u32) -> Self
```

**Location:** `session.rs:238`

---

### FUNCTION: `route_points`

**Documentation:**

```
Road points along the route edges.
```

**Signature:**

```rust
pub fn route_points(mut self, count: u32) -> Self
```

**Location:** `session.rs:244`

---

### FUNCTION: `set_passives`

**Documentation:**

```
Overrides the local player's armor and second passives (solo only).

Returns `true` when the override is held (or released), `false` for an
id the game has no passive for.
```

**Signature:**

```rust
pub fn set_passives(&self, armor: u32, second: u32) -> bool
```

**Location:** `session.rs:307`

---

### FUNCTION: `get_passives`

**Documentation:**

```
The local player's passives now.

Returns `None` when the record is not readable.
```

**Signature:**

```rust
pub fn get_passives(&self) -> Option<Passives>
```

**Location:** `session.rs:322`

---

### FUNCTION: `load_package`

**Documentation:**

```
Loads a package by its resource hash and holds it for the session.

Returns `HF_PACKAGE_RESIDENT` once the engine has all of it,
`HF_PACKAGE_LOADING` until then (call again to check), or 0 when refused
or failed.
```

**Signature:**

```rust
pub fn load_package(&self, package: u64) -> u32
```

**Location:** `session.rs:339`

---

### FUNCTION: `session`

**Documentation:**

```
The session's co-op role and host name.

Returns `None` only when the loader does not expose `session`.
```

**Signature:**

```rust
pub fn session(&self) -> Option<Session>
```

**Location:** `session.rs:354`

---

### FUNCTION: `game_state`

**Documentation:**

```
The game's state now (`HF_STATE_*`), or `HF_STATE_NONE`.
```

**Signature:**

```rust
pub fn game_state(&self) -> u32
```

**Location:** `session.rs:367`

---

### FUNCTION: `mods`

**Documentation:**

```
The `index`-th mod of the session, in load order.

Returns `None` past the last mod, or when the loader is too old.
```

**Signature:**

```rust
pub fn mods(&self, index: u32) -> Option<ModInfo>
```

**Location:** `session.rs:382`

---

### FUNCTION: `notice`

**Documentation:**

```
HellForge's latest message for the player.

`version` is 0 before the first notice. Returns `None` only when the
loader does not expose `notice`.
```

**Signature:**

```rust
pub fn notice(&self) -> Option<Notice>
```

**Location:** `session.rs:398`

---

### FUNCTION: `load_phase`

**Documentation:**

```
How this mod was set up: `HF_LOAD_BOOT` or `HF_LOAD_LIVE`.

Older loaders report `HF_LOAD_BOOT`.
```

**Signature:**

```rust
pub fn load_phase(&self) -> u32
```

**Location:** `session.rs:413`

---

### FUNCTION: `generation_capacity`

**Documentation:**

```
Asks the map generator for room in its arrays, or reads the planned
capacities.

`want` asks for at least those capacities; `None` only reads. Returns
the capacities planned and where each region lies in the block, or
`None` when refused (too late, or a field over its limit) or when the
loader is too old.
```

**Signature:**

```rust
pub fn generation_capacity( &self, want: Option<&GenerationCapacity>, ) -> Option<GenerationCapacity>
```

**Location:** `session.rs:432`

---

## File: `hf_api/stats.rs`

### STRUCT: `Stat`

**Documentation:**

```
A stats field as the stats files and the launcher's schema name it
(`get_stat`).
```

**Signature:**

```rust
pub struct Stat
```

**Location:** `stats.rs:14`

---

### FUNCTION: `new`

**Documentation:**

```
A stats field of `kind` in `component`.
```

**Signature:**

```rust
pub fn new(kind: impl Into<String>, component: impl Into<String>) -> Self
```

**Location:** `stats.rs:33`

---

### FUNCTION: `resource`

**Documentation:**

```
The entity resource.
```

**Signature:**

```rust
pub fn resource(mut self, resource: u64) -> Self
```

**Location:** `stats.rs:45`

---

### FUNCTION: `record`

**Documentation:**

```
A row id, or a delta's settings index.
```

**Signature:**

```rust
pub fn record(mut self, record: i64) -> Self
```

**Location:** `stats.rs:51`

---

### FUNCTION: `offset`

**Documentation:**

```
The field's offset.
```

**Signature:**

```rust
pub fn offset(mut self, offset: u32) -> Self
```

**Location:** `stats.rs:57`

---

### FUNCTION: `type_`

**Documentation:**

```
`HF_TYPE_*`.
```

**Signature:**

```rust
pub fn type_(mut self, type_: u32) -> Self
```

**Location:** `stats.rs:63`

---

### FUNCTION: `get_stat`

**Documentation:**

```
A stats field's value now and its base.

Covers the fields [`get_live`](Self::get_live) cannot (entity deltas,
for example). Returns `None` when the field is not in the snapshot or
has not been read yet.
```

**Signature:**

```rust
pub fn get_stat(&self, stat: &Stat) -> Option<LiveValue>
```

**Location:** `stats.rs:104`

---

### FUNCTION: `set_stat`

**Documentation:**

```
Changes a stats field live, where a stats file would write it at boot.

`value` is `None` to restore the value from before this session's live
change (or, with `HF_LIVE_BASE`, the base value). Returns
`HF_APPLIES_RESPAWN`, or 0 when refused.
```

**Signature:**

```rust
pub fn set_stat(&self, stat: &Stat, value: Option<Value>, flags: u32) -> u32
```

**Location:** `stats.rs:122`

---

### FUNCTION: `stats_source`

**Documentation:**

```
Whose stats the lobby plays with: `HF_STATS_HOST` or `HF_STATS_OWN`.
```

**Signature:**

```rust
pub fn stats_source(&self) -> u32
```

**Location:** `stats.rs:142`

---

## File: `hf_api/status.rs`

### FUNCTION: `set_status`

**Documentation:**

```
Sets the mod's status for the player.

One line, at most 191 bytes; `None` or an empty string clears it.
Returns `false` when the loader is too old or the text contains an
interior NUL byte.
```

**Signature:**

```rust
pub fn set_status(&self, text: Option<&str>) -> bool
```

**Location:** `status.rs:13`

---

## File: `hf_api/util.rs`

### FUNCTION: `wwise_id`

**Documentation:**

```
A Wwise event's id from its name (FNV-1 of the lower-case name).

This is the C SDK's `hf_wwise_id`: an event of the mod's data spec
"sounds", for the record fields that name sound events.
```

**Signature:**

```rust
pub fn wwise_id(name: &str) -> u32
```

**Location:** `util.rs:20`

---

## File: `hf_component.rs`

### STRUCT: `ProjectileWeapon`

**Documentation:**

```
`ProjectileWeaponComponentData` (component 321, 616-byte records): a
weapon that fires projectiles: what, how fast, its casings and firing
sounds.
```

**Signature:**

```rust
pub struct ProjectileWeapon
```

**Location:** `hf_component.rs:67`

---

### STRUCT: `WeaponData`

**Documentation:**

```
`WeaponDataComponentData` (component 236, 1232-byte records): a
weapon's handling: recoil, spread, sway, fire modes (the live
per-entity copy has another layout).
```

**Signature:**

```rust
pub struct WeaponData
```

**Location:** `hf_component.rs:274`

---

### STRUCT: `WeaponMagazine`

**Documentation:**

```
`WeaponMagazineComponentData` (component 5, 160-byte records): a
weapon's magazine: what it loads, how many rounds, spare magazines.
```

**Signature:**

```rust
pub struct WeaponMagazine
```

**Location:** `hf_component.rs:382`

---

### STRUCT: `Tag`

**Documentation:**

```
`TagComponentData` (component 3, 544-byte records): what an entity is,
as single-bit tags the game tests (kill credit, targeting...).
```

**Signature:**

```rust
pub struct Tag
```

**Location:** `hf_component.rs:442`

---

### STRUCT: `Mount`

**Documentation:**

```
`MountComponentData` (component 283, 120-byte records): what an entity
carries: five 24-byte slots, each made a child entity at spawn.
```

**Signature:**

```rust
pub struct Mount
```

**Location:** `hf_component.rs:471`

---

### STRUCT: `Behavior`

**Documentation:**

```
`BehaviorComponentData` (component 284, 12-byte records): the behaviour
an entity runs.
```

**Signature:**

```rust
pub struct Behavior
```

**Location:** `hf_component.rs:531`

---

### STRUCT: `LoadoutPackage`

**Documentation:**

```
`LoadoutPackageComponentData` (component 28, 32-byte records): the
package an entity's call-in loads.
```

**Signature:**

```rust
pub struct LoadoutPackage
```

**Location:** `hf_component.rs:564`

---

### STRUCT: `Deposit`

**Documentation:**

```
`DepositComponentData` (component 177, 152-byte records): what a
backpack or drone pack holds: ammunition or magazines.
```

**Signature:**

```rust
pub struct Deposit
```

**Location:** `hf_component.rs:601`

---

### STRUCT: `Health`

**Documentation:**

```
`HealthComponentData` (component 224, 22096-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct Health
```

**Location:** `hf_component.rs:639`

---

### STRUCT: `Jumppack`

**Documentation:**

```
`JumppackComponentData` (component 264, 280-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct Jumppack
```

**Location:** `hf_component.rs:2303`

---

### STRUCT: `Recharge`

**Documentation:**

```
`RechargeComponentData` (component 99, 4-byte records): (from the stats
schema).
```

**Signature:**

```rust
pub struct Recharge
```

**Location:** `hf_component.rs:2407`

---

### STRUCT: `Shield`

**Documentation:**

```
`ShieldComponentData` (component 94, 344-byte records): (from the stats
schema).
```

**Signature:**

```rust
pub struct Shield
```

**Location:** `hf_component.rs:2429`

---

### STRUCT: `HellpodPayload`

**Documentation:**

```
`HellpodPayloadComponentData` (component 164, 12-byte records): (from
the stats schema).
```

**Signature:**

```rust
pub struct HellpodPayload
```

**Location:** `hf_component.rs:2481`

---

### STRUCT: `SensorEye`

**Documentation:**

```
`SensorEyeComponentData` (component 191, 44-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct SensorEye
```

**Location:** `hf_component.rs:2505`

---

### STRUCT: `Turret`

**Documentation:**

```
`TurretComponentData` (component 248, 76-byte records): (from the stats
schema).
```

**Signature:**

```rust
pub struct Turret
```

**Location:** `hf_component.rs:2537`

---

### STRUCT: `WeaponWindUp`

**Documentation:**

```
`WeaponWindUpComponentData` (component 70, 36-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct WeaponWindUp
```

**Location:** `hf_component.rs:2585`

---

### STRUCT: `BeamWeapon`

**Documentation:**

```
`BeamWeaponComponentData` (component 270, 120-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct BeamWeapon
```

**Location:** `hf_component.rs:2613`

---

### STRUCT: `WeaponHeat`

**Documentation:**

```
`WeaponHeatComponentData` (component 266, 592-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct WeaponHeat
```

**Location:** `hf_component.rs:2649`

---

### STRUCT: `Eagle`

**Documentation:**

```
`EagleComponentData` (component 320, 152-byte records): (from the stats
schema).
```

**Signature:**

```rust
pub struct Eagle
```

**Location:** `hf_component.rs:2790`

---

### STRUCT: `Thrower`

**Documentation:**

```
`ThrowerComponentData` (component 258, 752-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct Thrower
```

**Location:** `hf_component.rs:2834`

---

### STRUCT: `Bombardment`

**Documentation:**

```
`BombardmentComponentData` (component 193, 192-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct Bombardment
```

**Location:** `hf_component.rs:2862`

---

### STRUCT: `Explosive`

**Documentation:**

```
`ExplosiveComponentData` (component 255, 360-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct Explosive
```

**Location:** `hf_component.rs:2931`

---

### STRUCT: `Throwable`

**Documentation:**

```
`ThrowableComponentData` (component 259, 360-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct Throwable
```

**Location:** `hf_component.rs:2973`

---

### STRUCT: `VehicleMotion`

**Documentation:**

```
`VehicleMotionComponentData` (component 225, 456-byte records): (from
the stats schema).
```

**Signature:**

```rust
pub struct VehicleMotion
```

**Location:** `hf_component.rs:3052`

---

### STRUCT: `WeaponCharge`

**Documentation:**

```
`WeaponChargeComponentData` (component 204, 216-byte records): (from
the stats schema).
```

**Signature:**

```rust
pub struct WeaponCharge
```

**Location:** `hf_component.rs:3076`

---

### STRUCT: `WeaponReload`

**Documentation:**

```
`WeaponReloadComponentData` (component 113, 80-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct WeaponReload
```

**Location:** `hf_component.rs:3187`

---

### STRUCT: `WeaponRounds`

**Documentation:**

```
`WeaponRoundsComponentData` (component 117, 136-byte records): (from
the stats schema).
```

**Signature:**

```rust
pub struct WeaponRounds
```

**Location:** `hf_component.rs:3302`

---

### STRUCT: `ArcWeapon`

**Documentation:**

```
`ArcWeaponComponentData` (component 265, 80-byte records): (from the
stats schema).
```

**Signature:**

```rust
pub struct ArcWeapon
```

**Location:** `hf_component.rs:3355`

---

### STRUCT: `SprayWeapon`

**Documentation:**

```
`SprayWeaponComponentData` (component 315, 224-byte records): a spray
weapon (flamethrowers, the Sterilizer, enemy sprays): the damage its
spray deals and the projectiles an enemy spray throws, all in the
weapon's own record (no shared settings row).
```

**Signature:**

```rust
pub struct SprayWeapon
```

**Location:** `hf_component.rs:3381`

---

### STRUCT: `HiveMind`

**Documentation:**

```
`HiveMindComponentData` (component 212, 1084-byte records): a mission's
enemy director: the mission's authored launch timer (HD2Runtime's
domains/missions.lua).
```

**Signature:**

```rust
pub struct HiveMind
```

**Location:** `hf_component.rs:3417`

---

### STRUCT: `OrbitalAbility`

**Documentation:**

```
`OrbitalAbilityComponentData` (component 308, 552-byte records):
OrbitalAbilityComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct OrbitalAbility
```

**Location:** `hf_component.rs:3831`

---

### STRUCT: `Rotation`

**Documentation:**

```
`RotationComponentData` (component 310, 312-byte records):
RotationComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct Rotation
```

**Location:** `hf_component.rs:3875`

---

### STRUCT: `Displacement`

**Documentation:**

```
`DisplacementComponentData` (component 274, 632-byte records):
DisplacementComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct Displacement
```

**Location:** `hf_component.rs:3907`

---

### STRUCT: `SeekingMissile`

**Documentation:**

```
`SeekingMissileComponentData` (component 196, 272-byte records):
SeekingMissileComponentData: a seeking missile's flight (speeds, turn
rates, guidance) and its spread.
```

**Signature:**

```rust
pub struct SeekingMissile
```

**Location:** `hf_component.rs:3976`

---

### STRUCT: `LoadoutEntry`

**Documentation:**

```
`LoadoutEntryComponentData` (component 29, 32-byte records):
LoadoutEntryComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct LoadoutEntry
```

**Location:** `hf_component.rs:4103`

---

### STRUCT: `HellpodRack`

**Documentation:**

```
`HellpodRackComponentData` (component 155, 568-byte records): a
call-in's hellpod rack: eight 64-byte slots (the item each delivers),
and how many spawn (+556).
```

**Signature:**

```rust
pub struct HellpodRack
```

**Location:** `hf_component.rs:4144`

---

### STRUCT: `Avatar`

**Documentation:**

```
`AvatarComponentData` (component 232, 852-byte records):
AvatarComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct Avatar
```

**Location:** `hf_component.rs:4216`

---

### STRUCT: `Inventory`

**Documentation:**

```
`InventoryComponentData` (component 241, 144-byte records):
InventoryComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct Inventory
```

**Location:** `hf_component.rs:4320`

---

### STRUCT: `MeleeWeapon`

**Documentation:**

```
`MeleeWeaponComponentData` (component 268, 192-byte records):
MeleeWeaponComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct MeleeWeapon
```

**Location:** `hf_component.rs:4344`

---

### STRUCT: `AbilityWeapon`

**Documentation:**

```
`AbilityWeaponComponentData` (component 267, 88-byte records): an
ability weapon's two fire modes: the ability each starts on the weapon
when it fires (the C4 detonator's, the silo's targeting remote's).
```

**Signature:**

```rust
pub struct AbilityWeapon
```

**Location:** `hf_component.rs:4369`

---

### STRUCT: `Unit`

**Documentation:**

```
`UnitComponentData` (component 88, 136-byte records): UnitComponentData
(fields from the stats schema).
```

**Signature:**

```rust
pub struct Unit
```

**Location:** `hf_component.rs:4417`

---

### STRUCT: `SquadTransportFormation`

**Documentation:**

```
`SquadTransportFormationComponentData` (component 122, 48-byte
records): SquadTransportFormationComponentData (fields from the stats
schema).
```

**Signature:**

```rust
pub struct SquadTransportFormation
```

**Location:** `hf_component.rs:4451`

---

### STRUCT: `SquadTransport`

**Documentation:**

```
`SquadTransportComponentData` (component 97, 136-byte records):
SquadTransportComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct SquadTransport
```

**Location:** `hf_component.rs:4487`

---

### STRUCT: `Gore`

**Documentation:**

```
`GoreComponentData` (component 230, 33488-byte records):
GoreComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct Gore
```

**Location:** `hf_component.rs:4515`

---

### STRUCT: `AiSpawner`

**Documentation:**

```
`AiSpawnerComponentData` (component 182, 196-byte records):
AiSpawnerComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct AiSpawner
```

**Location:** `hf_component.rs:4539`

---

### STRUCT: `StratagemBlocker`

**Documentation:**

```
`StratagemBlockerComponentData` (component 25, 20-byte records):
StratagemBlockerComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct StratagemBlocker
```

**Location:** `hf_component.rs:4595`

---

### STRUCT: `Bughole`

**Documentation:**

```
`BugholeComponentData` (component 216, 40-byte records):
BugholeComponentData (fields from the stats schema).
```

**Signature:**

```rust
pub struct Bughole
```

**Location:** `hf_component.rs:4623`

---

### STRUCT: `Equipment`

**Documentation:**

```
`EquipmentComponentData` (component 233, 232-byte records): how a held
item is wielded, holstered and dropped: nodes, timings, the Helldiver's
animations and grip.
```

**Signature:**

```rust
pub struct Equipment
```

**Location:** `hf_component.rs:4648`

---

### STRUCT: `Wieldable`

**Documentation:**

```
`WieldableComponentData` (component 111, 32-byte records): aiming down
sights and the events of taking it in hand.
```

**Signature:**

```rust
pub struct Wieldable
```

**Location:** `hf_component.rs:4813`

---

### STRUCT: `Attachable`

**Documentation:**

```
`AttachableComponentData` (component 262, 64-byte records): how it
attaches to a Helldiver or other unit, and its physics actor.
```

**Signature:**

```rust
pub struct Attachable
```

**Location:** `hf_component.rs:4859`

---

### STRUCT: `WeaponCustomization`

**Documentation:**

```
`WeaponCustomizationComponentData` (component 271, 4872-byte records):
a weapon's attachment slots, default attachments and the attachment
units it names itself.
```

**Signature:**

```rust
pub struct WeaponCustomization
```

**Location:** `hf_component.rs:4925`

---

### STRUCT: `AiEnemy`

**Documentation:**

```
`AiEnemyComponentData` (component 302, 732-byte records): an enemy's AI
behaviours: each state's movement settings, its charge.
```

**Signature:**

```rust
pub struct AiEnemy
```

**Location:** `hf_component.rs:4992`

---

### STRUCT: `Locomotion`

**Documentation:**

```
`LocomotionComponentData` (component 311, 4624-byte records): how an
enemy's legs move it: eight locomotion sets (animation speed bands,
turn animations), its acceleration and deceleration.
```

**Signature:**

```rust
pub struct Locomotion
```

**Location:** `hf_component.rs:5087`

---

### STRUCT: `StatusEffectReceiver`

**Documentation:**

```
`StatusEffectReceiverComponentData` (component 307, 46600-byte
records): the statuses an entity takes: 8 zones of 33 susceptibility
entries (0xB0 each, packed up to the first type 0; zone 0 at +8) and 8
duration multipliers at +0xB5C8.
```

**Signature:**

```rust
pub struct StatusEffectReceiver
```

**Location:** `hf_component.rs:5117`

---

### STRUCT: `ComponentMut`

**Documentation:**

```
An entity's component record, as [`HellForgeApi::component_mut`] lends it.

Its edits are written back into the loader's record when it drops, leaving
the record's padding as it is.
```

**Signature:**

```rust
pub struct ComponentMut<'a, T: Component>
```

**Location:** `hf_component.rs:5804`

---

### FUNCTION: `component`

**Documentation:**

```
An entity's own record of component `T`, after
`HF_EVENT_ENTITIES_READY`.

Returns a copy of the record's named fields: `None` when the entity does
not own the record, owns several, the loader is older than SDK 6, or its
layout is unknown.
```

**Signature:**

```rust
pub fn component<T: Component>(&self, entity: HfRef) -> Option<T>
```

**Location:** `hf_component.rs:5836`

---

### FUNCTION: `component_mut`

**Documentation:**

```
An entity's own record of component `T`, for writing.

The returned guard's fields are written back into the loader's record
when it drops.

# Safety
Only write the record of an entity a mod added: its records are
writable. A vanilla entity's record is the game's read-only data, and
writing through it crashes the game. The caller must also make sure no
other reference or game code touches the record at the same time, and
must call on the game thread. The guard must not outlive that update:
it writes every named field back when it drops.
```

**Signature:**

```rust
pub unsafe fn component_mut<T: Component>(&self, entity: HfRef) -> Option<ComponentMut<'_, T>>
```

**Location:** `hf_component.rs:5854`

---

### FUNCTION: `shared_component`

**Documentation:**

```
The record of component `T` that `resource` owns, after
`HF_EVENT_ENTITIES_READY`.

This is [`component_record`](Self::component_record) with the type
applied: it returns a copy of the record's named fields and its stride,
or `None` when the resource owns no such record, owns several, or shares
it with another entity.

Unlike [`component`](Self::component), this lookup has no layout or size
check, so `T` must match the record the resource actually owns.
```

**Signature:**

```rust
pub fn shared_component<T: Component>(&self, resource: u64) -> Option<(T, u32)>
```

**Location:** `hf_component.rs:5874`

---

## File: `hf_content.rs`

### STRUCT: `Weapon`

**Documentation:**

```
A new arsenal weapon (SDK 2, `add_weapon`).

```ignore
Weapon::new(HF_ITEM_AR23_LIBERATOR, "yourname/mod/rifle_gold")
.designation("AR-23G")
.name("Liberator Gold")
.register(api);
```
```

**Signature:**

```rust
pub struct Weapon
```

**Location:** `hf_content.rs:36`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla weapon `base` with the mod's model `unit`.
```

**Signature:**

```rust
pub fn new(base: u32, unit: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:53`

---

### FUNCTION: `designation`

**Documentation:**

```
Its short designation (`"AR-23G"`); absent keeps the base's.
```

**Signature:**

```rust
pub fn designation(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:71`

---

### FUNCTION: `name`

**Documentation:**

```
Its player-facing name; absent keeps the base's text.
```

**Signature:**

```rust
pub fn name(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:77`

---

### FUNCTION: `description`

**Documentation:**

```
Its description; absent keeps the base's.
```

**Signature:**

```rust
pub fn description(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:83`

---

### FUNCTION: `own_components`

**Documentation:**

```
Components it gets records of its own in.
```

**Signature:**

```rust
pub fn own_components<I, S>(mut self, components: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>,
```

**Location:** `hf_content.rs:89`

---

### FUNCTION: `projectile`

**Documentation:**

```
The projectile it fires; 0 keeps the base's.
```

**Signature:**

```rust
pub fn projectile(mut self, projectile: u32) -> Self
```

**Location:** `hf_content.rs:99`

---

### FUNCTION: `sound_from`

**Documentation:**

```
A vanilla weapon whose firing sounds it makes; 0 keeps the base's.
```

**Signature:**

```rust
pub fn sound_from(mut self, weapon: u32) -> Self
```

**Location:** `hf_content.rs:105`

---

### FUNCTION: `own_all`

**Documentation:**

```
Whether it gets a record of its own in every component of its base.
```

**Signature:**

```rust
pub fn own_all(mut self, own_all: bool) -> Self
```

**Location:** `hf_content.rs:111`

---

### FUNCTION: `beam`

**Documentation:**

```
The beam it fires; 0 keeps the base's.
```

**Signature:**

```rust
pub fn beam(mut self, beam: u32) -> Self
```

**Location:** `hf_content.rs:117`

---

### FUNCTION: `arc`

**Documentation:**

```
The arc it fires; 0 keeps the base's.
```

**Signature:**

```rust
pub fn arc(mut self, arc: u32) -> Self
```

**Location:** `hf_content.rs:123`

---

### FUNCTION: `spray_damage`

**Documentation:**

```
The damage its spray deals (SDK 20); 0 keeps the base's.
```

**Signature:**

```rust
pub fn spray_damage(mut self, damage: u32) -> Self
```

**Location:** `hf_content.rs:129`

---

### STRUCT: `EntityPart`

**Documentation:**

```
A part of an entity (SDK 17, [`Entity::parts`]): a component's name and the
entity whose record it takes.
```

**Signature:**

```rust
pub struct EntityPart
```

**Location:** `hf_content.rs:192`

---

### FUNCTION: `new`

**Documentation:**

```
A part taking `from`'s `component` record.
```

**Signature:**

```rust
pub fn new(component: impl Into<String>, from: u64) -> Self
```

**Location:** `hf_content.rs:201`

---

### STRUCT: `Entity`

**Documentation:**

```
A new entity of any kind (SDK 4, `add_entity`).
```

**Signature:**

```rust
pub struct Entity
```

**Location:** `hf_content.rs:211`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla entity `base` under the unique resource `name`.

`base` may be 0 when [`parts`](Self::parts) names every component.
```

**Signature:**

```rust
pub fn new(base: u64, name: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:229`

---

### FUNCTION: `unit`

**Documentation:**

```
A unit resource for its model; absent keeps the base's.
```

**Signature:**

```rust
pub fn unit(mut self, resource: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:246`

---

### FUNCTION: `own_components`

**Documentation:**

```
Components it gets records of its own in.
```

**Signature:**

```rust
pub fn own_components<I, S>(mut self, components: I) -> Self where I: IntoIterator<Item = S>, S: Into<String>,
```

**Location:** `hf_content.rs:252`

---

### FUNCTION: `behaviour`

**Documentation:**

```
The behaviour it runs; 0 keeps the base's.
```

**Signature:**

```rust
pub fn behaviour(mut self, behaviour: u32) -> Self
```

**Location:** `hf_content.rs:262`

---

### FUNCTION: `model_from`

**Documentation:**

```
A vanilla entity whose model it takes; 0 keeps the base's.
```

**Signature:**

```rust
pub fn model_from(mut self, entity: u64) -> Self
```

**Location:** `hf_content.rs:268`

---

### FUNCTION: `own_all`

**Documentation:**

```
Whether it gets a record of its own in every component of its base.
```

**Signature:**

```rust
pub fn own_all(mut self, own_all: bool) -> Self
```

**Location:** `hf_content.rs:274`

---

### FUNCTION: `title`

**Documentation:**

```
Its player-facing title; absent keeps the base's.
```

**Signature:**

```rust
pub fn title(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:280`

---

### FUNCTION: `designation`

**Documentation:**

```
Its designation (`"A/MG-101"`); absent keeps the base's.
```

**Signature:**

```rust
pub fn designation(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:286`

---

### FUNCTION: `description`

**Documentation:**

```
Its description; absent keeps the base's.
```

**Signature:**

```rust
pub fn description(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:292`

---

### FUNCTION: `parts`

**Documentation:**

```
Its components one by one, for an entity assembled from parts.
```

**Signature:**

```rust
pub fn parts<I>(mut self, parts: I) -> Self where I: IntoIterator<Item = EntityPart>,
```

**Location:** `hf_content.rs:298`

---

### STRUCT: `Behaviour`

**Documentation:**

```
A new behaviour (SDK 4, `add_behaviour`).
```

**Signature:**

```rust
pub struct Behaviour
```

**Location:** `hf_content.rs:388`

---

### FUNCTION: `new`

**Documentation:**

```
An extension of vanilla behaviour `base`.
```

**Signature:**

```rust
pub fn new(base: u32) -> Self
```

**Location:** `hf_content.rs:401`

---

### FUNCTION: `hold_seconds`

**Documentation:**

```
How long it holds at the beacon; 0 keeps the base's.
```

**Signature:**

```rust
pub fn hold_seconds(mut self, seconds: f32) -> Self
```

**Location:** `hf_content.rs:415`

---

### FUNCTION: `orbit_radius`

**Documentation:**

```
Metres around the beacon while it holds; 0 hovers in place.
```

**Signature:**

```rust
pub fn orbit_radius(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:421`

---

### FUNCTION: `orbit_height`

**Documentation:**

```
Metres above the beacon while it orbits.
```

**Signature:**

```rust
pub fn orbit_height(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:427`

---

### FUNCTION: `face_target`

**Documentation:**

```
Whether it turns its body toward its turret's target while it holds.
```

**Signature:**

```rust
pub fn face_target(mut self, face_target: bool) -> Self
```

**Location:** `hf_content.rs:433`

---

### FUNCTION: `burst_seconds`

**Documentation:**

```
A turret's burst length; 0 fires as long as it keeps a target.
```

**Signature:**

```rust
pub fn burst_seconds(mut self, seconds: f32) -> Self
```

**Location:** `hf_content.rs:439`

---

### FUNCTION: `reserve_rounds`

**Documentation:**

```
A turret's rounds beyond its magazine.
```

**Signature:**

```rust
pub fn reserve_rounds(mut self, rounds: u32) -> Self
```

**Location:** `hf_content.rs:445`

---

### FUNCTION: `aim_height`

**Documentation:**

```
A turret's aim height above its target's feet; 0 uses the game's aim.
```

**Signature:**

```rust
pub fn aim_height(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:451`

---

### STRUCT: `Damage`

**Documentation:**

```
A new damage type (SDK 3, `add_damage`).
```

**Signature:**

```rust
pub struct Damage
```

**Location:** `hf_content.rs:480`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla damage `base` under the unique log `name`.
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:488`

---

### FUNCTION: `scale`

**Documentation:**

```
A multiplier on its standard and durable damage; 0 means 1.
```

**Signature:**

```rust
pub fn scale(mut self, scale: f32) -> Self
```

**Location:** `hf_content.rs:497`

---

### STRUCT: `Explosion`

**Documentation:**

```
A new explosion type (SDK 17, `add_explosion`).
```

**Signature:**

```rust
pub struct Explosion
```

**Location:** `hf_content.rs:527`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla explosion `base` under the unique log `name`.
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:539`

---

### FUNCTION: `damage`

**Documentation:**

```
The damage it deals; 0 keeps the base's.
```

**Signature:**

```rust
pub fn damage(mut self, damage: u32) -> Self
```

**Location:** `hf_content.rs:552`

---

### FUNCTION: `inner_radius`

**Documentation:**

```
Its inner radius in metres; 0 keeps the base's.
```

**Signature:**

```rust
pub fn inner_radius(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:558`

---

### FUNCTION: `outer_radius`

**Documentation:**

```
Its outer radius in metres; 0 keeps the base's.
```

**Signature:**

```rust
pub fn outer_radius(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:564`

---

### FUNCTION: `shockwave_radius`

**Documentation:**

```
Its shockwave radius in metres; 0 keeps the base's.
```

**Signature:**

```rust
pub fn shockwave_radius(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:570`

---

### FUNCTION: `arc`

**Documentation:**

```
The arc it chains; 0 keeps the base's.
```

**Signature:**

```rust
pub fn arc(mut self, arc: u32) -> Self
```

**Location:** `hf_content.rs:576`

---

### STRUCT: `Beam`

**Documentation:**

```
A new beam type (SDK 17, `add_beam`).
```

**Signature:**

```rust
pub struct Beam
```

**Location:** `hf_content.rs:610`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla beam `base` under the unique log `name`.
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:620`

---

### FUNCTION: `damage`

**Documentation:**

```
The damage it deals; 0 keeps the base's.
```

**Signature:**

```rust
pub fn damage(mut self, damage: u32) -> Self
```

**Location:** `hf_content.rs:631`

---

### FUNCTION: `radius`

**Documentation:**

```
Its radius in metres; 0 keeps the base's.
```

**Signature:**

```rust
pub fn radius(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:637`

---

### FUNCTION: `length`

**Documentation:**

```
Its length in metres; 0 keeps the base's.
```

**Signature:**

```rust
pub fn length(mut self, metres: f32) -> Self
```

**Location:** `hf_content.rs:643`

---

### STRUCT: `Arc`

**Documentation:**

```
A new arc type (SDK 17, `add_arc`).
```

**Signature:**

```rust
pub struct Arc
```

**Location:** `hf_content.rs:675`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla arc `base` under the unique log `name`.
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:683`

---

### FUNCTION: `damage`

**Documentation:**

```
The damage it deals; 0 keeps the base's.
```

**Signature:**

```rust
pub fn damage(mut self, damage: u32) -> Self
```

**Location:** `hf_content.rs:692`

---

### STRUCT: `StratagemCategory`

**Documentation:**

```
A stratagem selection-screen heading (SDK 8, `add_stratagem_category`).
```

**Signature:**

```rust
pub struct StratagemCategory
```

**Location:** `hf_content.rs:722`

---

### FUNCTION: `new`

**Documentation:**

```
A heading under the shared identity `name`, titled `title`.
```

**Signature:**

```rust
pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:730`

---

### FUNCTION: `sort_order`

**Documentation:**

```
Its place among the headings; lower comes first.
```

**Signature:**

```rust
pub fn sort_order(mut self, sort_order: i32) -> Self
```

**Location:** `hf_content.rs:739`

---

### STRUCT: `EditorEntity`

**Documentation:**

```
An entity a stratagem's editor page shows, and the vanilla entity whose
fields it shows for it.
```

**Signature:**

```rust
pub struct EditorEntity
```

**Location:** `hf_content.rs:782`

---

### FUNCTION: `new`

**Documentation:**

```
`entity` standing in for the vanilla entity `like`.
```

**Signature:**

```rust
pub const fn new(entity: u64, like: u64) -> Self
```

**Location:** `hf_content.rs:791`

---

### STRUCT: `Stratagem`

**Documentation:**

```
A new stratagem (SDK 4, `add_stratagem`).
```

**Signature:**

```rust
pub struct Stratagem
```

**Location:** `hf_content.rs:798`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla stratagem `base` under the unique identity `name`.
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:821`

---

### FUNCTION: `title`

**Documentation:**

```
The name players see; absent keeps the base's.
```

**Signature:**

```rust
pub fn title(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:845`

---

### FUNCTION: `description`

**Documentation:**

```
Its description; absent keeps the base's.
```

**Signature:**

```rust
pub fn description(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:851`

---

### FUNCTION: `code`

**Documentation:**

```
Its input code, 1 to 9 of `U`, `D`, `L`, `R`; absent keeps the base's.
```

**Signature:**

```rust
pub fn code(mut self, code: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:857`

---

### FUNCTION: `icon`

**Documentation:**

```
The resource name of its icon; absent keeps the base's.
```

**Signature:**

```rust
pub fn icon(mut self, icon: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:863`

---

### FUNCTION: `cooldown`

**Documentation:**

```
Its cooldown in seconds; 0 keeps the base's.
```

**Signature:**

```rust
pub fn cooldown(mut self, seconds: f32) -> Self
```

**Location:** `hf_content.rs:869`

---

### FUNCTION: `uses`

**Documentation:**

```
Its uses; 0 keeps the base's, -1 is unlimited.
```

**Signature:**

```rust
pub fn uses(mut self, uses: i32) -> Self
```

**Location:** `hf_content.rs:875`

---

### FUNCTION: `payload`

**Documentation:**

```
What a call spawns, up to 8 entity resources.
```

**Signature:**

```rust
pub fn payload<I>(mut self, payload: I) -> Self where I: IntoIterator<Item = u64>,
```

**Location:** `hf_content.rs:881`

---

### FUNCTION: `package`

**Documentation:**

```
A package it loads for the mission; `u64::MAX` for none.
```

**Signature:**

```rust
pub fn package(mut self, package: u64) -> Self
```

**Location:** `hf_content.rs:890`

---

### FUNCTION: `loads_item`

**Documentation:**

```
A loadout item whose package it also loads.
```

**Signature:**

```rust
pub fn loads_item(mut self, item: u32) -> Self
```

**Location:** `hf_content.rs:896`

---

### FUNCTION: `category`

**Documentation:**

```
Its loadout section and ping colour; 0 keeps the base's.
```

**Signature:**

```rust
pub fn category(mut self, category: u32) -> Self
```

**Location:** `hf_content.rs:902`

---

### FUNCTION: `beam`

**Documentation:**

```
Its beacon's beam; 0 keeps the base's.
```

**Signature:**

```rust
pub fn beam(mut self, beam: u32) -> Self
```

**Location:** `hf_content.rs:908`

---

### FUNCTION: `flags`

**Documentation:**

```
Its traits ORed together; 0 keeps the base's.
```

**Signature:**

```rust
pub fn flags(mut self, flags: u32) -> Self
```

**Location:** `hf_content.rs:914`

---

### FUNCTION: `editor_like`

**Documentation:**

```
The vanilla stratagem whose editor page it takes; 0 keeps the base's.
```

**Signature:**

```rust
pub fn editor_like(mut self, stratagem: u32) -> Self
```

**Location:** `hf_content.rs:920`

---

### FUNCTION: `editor_entities`

**Documentation:**

```
The entities its editor page shows.
```

**Signature:**

```rust
pub fn editor_entities<I>(mut self, entities: I) -> Self where I: IntoIterator<Item = EditorEntity>,
```

**Location:** `hf_content.rs:926`

---

### FUNCTION: `selection_category`

**Documentation:**

```
Its heading handle; 0 uses the vanilla section.
```

**Signature:**

```rust
pub fn selection_category(mut self, category: u32) -> Self
```

**Location:** `hf_content.rs:935`

---

### FUNCTION: `selection_order`

**Documentation:**

```
Its place under its heading; lower comes first.
```

**Signature:**

```rust
pub fn selection_order(mut self, order: i32) -> Self
```

**Location:** `hf_content.rs:941`

---

### STRUCT: `Projectile`

**Documentation:**

```
A new projectile type (SDK 3, `add_projectile`).
```

**Signature:**

```rust
pub struct Projectile
```

**Location:** `hf_content.rs:1031`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla projectile `base` under the unique log `name`.
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:1044`

---

### FUNCTION: `damage`

**Documentation:**

```
The damage its hits deal; 0 keeps the base's.
```

**Signature:**

```rust
pub fn damage(mut self, damage: u32) -> Self
```

**Location:** `hf_content.rs:1058`

---

### FUNCTION: `visual_from`

**Documentation:**

```
A vanilla type whose spawn effects it takes; 0 keeps the base's.
```

**Signature:**

```rust
pub fn visual_from(mut self, projectile: u32) -> Self
```

**Location:** `hf_content.rs:1064`

---

### FUNCTION: `spawn_effect`

**Documentation:**

```
A particles resource for its main effect.
```

**Signature:**

```rust
pub fn spawn_effect(mut self, resource: u64) -> Self
```

**Location:** `hf_content.rs:1070`

---

### FUNCTION: `flight_effect`

**Documentation:**

```
A particles resource for its second effect.
```

**Signature:**

```rust
pub fn flight_effect(mut self, resource: u64) -> Self
```

**Location:** `hf_content.rs:1076`

---

### FUNCTION: `impact_explosion`

**Documentation:**

```
The explosion of a hit; 0 keeps the base's.
```

**Signature:**

```rust
pub fn impact_explosion(mut self, explosion: u32) -> Self
```

**Location:** `hf_content.rs:1082`

---

### FUNCTION: `expiry_explosion`

**Documentation:**

```
The explosion of the end of its flight; 0 keeps the base's.
```

**Signature:**

```rust
pub fn expiry_explosion(mut self, explosion: u32) -> Self
```

**Location:** `hf_content.rs:1088`

---

### STRUCT: `Difficulty`

**Documentation:**

```
A new difficulty level (SDK 5, `add_difficulty`).
```

**Signature:**

```rust
pub struct Difficulty
```

**Location:** `hf_content.rs:1123`

---

### FUNCTION: `new`

**Documentation:**

```
Level 11 under the unique resource `name`, titled `title`.
```

**Signature:**

```rust
pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:1144`

---

### FUNCTION: `description`

**Documentation:**

```
Its description; the game shows none.
```

**Signature:**

```rust
pub fn description(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:1166`

---

### FUNCTION: `encounter_points`

**Documentation:**

```
The spawn budget of patrols, drops and breaches.
```

**Signature:**

```rust
pub fn encounter_points(mut self, points: f32) -> Self
```

**Location:** `hf_content.rs:1172`

---

### FUNCTION: `guardforce_points`

**Documentation:**

```
The budget of the map's guards.
```

**Signature:**

```rust
pub fn guardforce_points(mut self, points: f32) -> Self
```

**Location:** `hf_content.rs:1178`

---

### FUNCTION: `spawner_cooldown`

**Documentation:**

```
Seconds between the shared spawners' waves.
```

**Signature:**

```rust
pub fn spawner_cooldown(mut self, seconds: f32) -> Self
```

**Location:** `hf_content.rs:1184`

---

### FUNCTION: `icon`

**Documentation:**

```
An icon resource the mod's data provides; absent keeps the base's.
```

**Signature:**

```rust
pub fn icon(mut self, icon: impl Into<String>) -> Self
```

**Location:** `hf_content.rs:1190`

---

### FUNCTION: `map_scale`

**Documentation:**

```
The playable radius relative to level 10's.
```

**Signature:**

```rust
pub fn map_scale(mut self, scale: f32) -> Self
```

**Location:** `hf_content.rs:1196`

---

### FUNCTION: `optional_objectives`

**Documentation:**

```
Optional objectives a mission draws from its list.
```

**Signature:**

```rust
pub fn optional_objectives(mut self, objectives: u32) -> Self
```

**Location:** `hf_content.rs:1202`

---

### FUNCTION: `major_objectives`

**Documentation:**

```
Secondary objectives a mission draws from its list.
```

**Signature:**

```rust
pub fn major_objectives(mut self, objectives: u32) -> Self
```

**Location:** `hf_content.rs:1208`

---

### FUNCTION: `outpost_scale`

**Documentation:**

```
Enemy outposts of each size relative to level 10's.
```

**Signature:**

```rust
pub fn outpost_scale(mut self, scale: f32) -> Self
```

**Location:** `hf_content.rs:1214`

---

### FUNCTION: `mission_minutes`

**Documentation:**

```
Every mission's countdown at this level, 1 to 75; 0 keeps its own.
```

**Signature:**

```rust
pub fn mission_minutes(mut self, minutes: f32) -> Self
```

**Location:** `hf_content.rs:1220`

---

### FUNCTION: `flags`

**Documentation:**

```
`HF_DIFFICULTY_*` flags.
```

**Signature:**

```rust
pub fn flags(mut self, flags: u32) -> Self
```

**Location:** `hf_content.rs:1226`

---

### FUNCTION: `patrol_frequency`

**Documentation:**

```
How often roaming patrols come, relative to level 10's.
```

**Signature:**

```rust
pub fn patrol_frequency(mut self, frequency: f32) -> Self
```

**Location:** `hf_content.rs:1232`

---

### FUNCTION: `patrol_cap`

**Documentation:**

```
The most living patrol enemies, relative to level 10's.
```

**Signature:**

```rust
pub fn patrol_cap(mut self, cap: f32) -> Self
```

**Location:** `hf_content.rs:1238`

---

### FUNCTION: `mission_stratagem`

**Documentation:**

```
A stratagem every mission at the level grants every player.
```

**Signature:**

```rust
pub fn mission_stratagem(mut self, stratagem: u32) -> Self
```

**Location:** `hf_content.rs:1244`

---

### STRUCT: `Ability`

**Documentation:**

```
A new ability (SDK 7, `add_ability`).
```

**Signature:**

```rust
pub struct Ability
```

**Location:** `hf_content.rs:1310`

---

### FUNCTION: `new`

**Documentation:**

```
A hold with no base ability.
```

**Signature:**

```rust
pub fn new() -> Self
```

**Location:** `hf_content.rs:1336`

---

### FUNCTION: `base`

**Documentation:**

```
The vanilla ability it runs after its hold; 0 finishes when the hold ends.
```

**Signature:**

```rust
pub fn base(mut self, base: u32) -> Self
```

**Location:** `hf_content.rs:1341`

---

### FUNCTION: `hold_seconds`

**Documentation:**

```
The hold in seconds, 0 to 600.
```

**Signature:**

```rust
pub fn hold_seconds(mut self, seconds: f32) -> Self
```

**Location:** `hf_content.rs:1347`

---

### FUNCTION: `start_event`

**Documentation:**

```
The Wwise event posted when it is set off.
```

**Signature:**

```rust
pub fn start_event(mut self, event: u32) -> Self
```

**Location:** `hf_content.rs:1353`

---

### FUNCTION: `second_event`

**Documentation:**

```
The Wwise event posted every whole second of the hold.
```

**Signature:**

```rust
pub fn second_event(mut self, event: u32) -> Self
```

**Location:** `hf_content.rs:1359`

---

### FUNCTION: `final_event`

**Documentation:**

```
The Wwise event posted when the hold ends and the base starts.
```

**Signature:**

```rust
pub fn final_event(mut self, event: u32) -> Self
```

**Location:** `hf_content.rs:1365`

---

### FUNCTION: `package`

**Documentation:**

```
The package holding the sounds' bank; 0 for none.
```

**Signature:**

```rust
pub fn package(mut self, package: u64) -> Self
```

**Location:** `hf_content.rs:1371`

---

### FUNCTION: `flags`

**Documentation:**

```
`HF_ABILITY_*` flags.
```

**Signature:**

```rust
pub fn flags(mut self, flags: u32) -> Self
```

**Location:** `hf_content.rs:1377`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its loadout id, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1413`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its resource id, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u64
```

**Location:** `hf_content.rs:1420`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its id, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1427`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its id, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1434`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its type, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1441`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its type, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1448`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its type, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1455`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its handle, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1462`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its type, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1469`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its type, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1476`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns 11, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1483`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its id, or 0 on failure.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_content.rs:1490`

---

### STRUCT: `Content`

**Documentation:**

```
Content mods added (SDK 7, `content`).
```

**Signature:**

```rust
pub struct Content
```

**Location:** `hf_content.rs:1497`

---

## File: `hf_customization.rs`

### FUNCTION: `add_attachment`

**Documentation:**

```
Adds a new weapon attachment (call from `hellforge_mod_init`, after the
weapons it names).

Returns the new item's id (1 and up), or 0 on failure.

Prefer [`Attachment`], which fills the struct, its strings and its
weapon array.

# Safety
`attachment` must be a zeroed `HfAttachment` whose `size` is set, and
every pointer it sets must stay valid for the call.
```

**Signature:**

```rust
pub unsafe fn add_attachment(&self, attachment: &HfAttachment) -> u32
```

**Location:** `hf_customization.rs:37`

---

### FUNCTION: `add_pattern`

**Documentation:**

```
Adds a new pattern (call from `hellforge_mod_init`).

Returns the pattern's id (1 and up), or 0 on failure.

Prefer [`Pattern`], which fills the struct, its strings and its arrays.

# Safety
`pattern` must be a zeroed `HfPattern` whose `size` is set, and every
pointer it sets must stay valid for the call.
```

**Signature:**

```rust
pub unsafe fn add_pattern(&self, pattern: &HfPattern) -> u32
```

**Location:** `hf_customization.rs:58`

---

### STRUCT: `Attachment`

**Documentation:**

```
A new weapon attachment (SDK 17, `add_attachment`).

```ignore
Attachment::new(0x73CA1B5E, "yourname/your_mod/drum", [rifle_id])
.unit(api.resource_hash("yourname/your_mod/drum_magazine"))
.name_text("Drum")
.register(api);
```
```

**Signature:**

```rust
pub struct Attachment
```

**Location:** `hf_customization.rs:80`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla item `base`, offered on `weapons` (1 to 16 ids
[`HellForgeApi::add_weapon`] returned).
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>, weapons: impl IntoIterator<Item = u32>) -> Self
```

**Location:** `hf_customization.rs:92`

---

### FUNCTION: `unit`

**Documentation:**

```
Its model: a resource id ([`HellForgeApi::resource_hash`]) drawn at the
weapon's `attach_` joint; 0 keeps the base's.
```

**Signature:**

```rust
pub fn unit(mut self, resource: u64) -> Self
```

**Location:** `hf_customization.rs:105`

---

### FUNCTION: `name_text`

**Documentation:**

```
Its name in the armory; absent keeps the base's.
```

**Signature:**

```rust
pub fn name_text(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_customization.rs:111`

---

### FUNCTION: `description`

**Documentation:**

```
Its description in the armory; absent keeps the base's.
```

**Signature:**

```rust
pub fn description(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_customization.rs:117`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its id (1 and up), or 0 on failure.

Fails when the loader is older than SDK 17, the weapon list is empty or
longer than 16, or a string has an interior NUL byte.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_customization.rs:126`

---

### STRUCT: `Pattern`

**Documentation:**

```
A new pattern (SDK 18, `add_pattern`).

```ignore
Pattern::new(0x8F739A74, "yourname/your_mod/tiger") // Forest Camo, a paint
.swap(0x6C93BF50B44EFBEE, api.resource_hash("yourname/your_mod/patterns/tiger"))
.colour([0.6, 0.35, 0.1])
.register(api);
```
```

**Signature:**

```rust
pub struct Pattern
```

**Location:** `hf_customization.rs:184`

---

### FUNCTION: `new`

**Documentation:**

```
A copy of vanilla pattern `base`: a weapon paint or a unit skin (not a
default).
```

**Signature:**

```rust
pub fn new(base: u32, name: impl Into<String>) -> Self
```

**Location:** `hf_customization.rs:198`

---

### FUNCTION: `name_text`

**Documentation:**

```
Its name in the armory or hangar; absent keeps the base's.
```

**Signature:**

```rust
pub fn name_text(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_customization.rs:212`

---

### FUNCTION: `description`

**Documentation:**

```
A weapon pattern's description; absent keeps the base's.
```

**Signature:**

```rust
pub fn description(mut self, text: impl Into<String>) -> Self
```

**Location:** `hf_customization.rs:218`

---

### FUNCTION: `pattern_lut`

**Documentation:**

```
A unit skin's pattern colour: a `pattern_lut` resource id
([`HellForgeApi::resource_hash`]); 0 keeps the base's.
```

**Signature:**

```rust
pub fn pattern_lut(mut self, resource: u64) -> Self
```

**Location:** `hf_customization.rs:225`

---

### FUNCTION: `swap`

**Documentation:**

```
Replaces one of the base's textures (`from`) with one of the mod's
(`to`), by resource id.
```

**Signature:**

```rust
pub fn swap(mut self, from: u64, to: u64) -> Self
```

**Location:** `hf_customization.rs:232`

---

### FUNCTION: `swaps`

**Documentation:**

```
Replaces several of the base's textures at once.
```

**Signature:**

```rust
pub fn swaps(mut self, swaps: impl IntoIterator<Item = (u64, u64)>) -> Self
```

**Location:** `hf_customization.rs:238`

---

### FUNCTION: `colour`

**Documentation:**

```
A swatch colour on its card, linear RGB.
```

**Signature:**

```rust
pub fn colour(mut self, colour: [f32
```

**Location:** `hf_customization.rs:244`

---

### FUNCTION: `colours`

**Documentation:**

```
The swatch colours on its card (up to 8); absent keeps the base's.
```

**Signature:**

```rust
pub fn colours(mut self, colours: impl IntoIterator<Item = [f32
```

**Location:** `hf_customization.rs:250`

---

### FUNCTION: `weapons`

**Documentation:**

```
A weapon pattern's weapons (up to 16 ids); empty means every weapon
offering the base. Not read for unit skins.
```

**Signature:**

```rust
pub fn weapons(mut self, weapons: impl IntoIterator<Item = u32>) -> Self
```

**Location:** `hf_customization.rs:257`

---

### FUNCTION: `register`

**Documentation:**

```
Adds it; returns its id (1 and up), or 0 on failure.

Fails when the loader is older than SDK 18, there are more than 16
texture swaps or 8 colours, more than 16 weapons, or a string has an
interior NUL byte.
```

**Signature:**

```rust
pub fn register(&self, api: &HellForgeApi) -> u32
```

**Location:** `hf_customization.rs:267`

---

## File: `hf_functions.rs`

### FUNCTION: `consume_damage_event`

**Documentation:**

```
The `ConsumeDamageEvent` function (`game.dll+0x12A7D40`), or `None`.

It takes one damage event from this machine's queue in the frame's
drain, before `ApplyDamage`'s armour and multipliers.
```

**Signature:**

```rust
pub fn consume_damage_event(&self) -> Option<ConsumeDamageEventFn>
```

**Location:** `hf_functions.rs:112`

---

### FUNCTION: `kill_dispatch`

**Documentation:**

```
The `KillDispatch` function (`game.dll+0xB96310`), or `None`.
```

**Signature:**

```rust
pub fn kill_dispatch(&self) -> Option<KillDispatchFn>
```

**Location:** `hf_functions.rs:117`

---

### FUNCTION: `activate_stratagem_beacon`

**Documentation:**

```
The `ActivateStratagemBeacon` function (`game.dll+0x6ABDB0`), or
`None`.
```

**Signature:**

```rust
pub fn activate_stratagem_beacon(&self) -> Option<ActivateStratagemBeaconFn>
```

**Location:** `hf_functions.rs:123`

---

### FUNCTION: `spawn_entity`

**Documentation:**

```
The `SpawnEntity` function (`game.dll+0xFDC140`), or `None`.
```

**Signature:**

```rust
pub fn spawn_entity(&self) -> Option<SpawnEntityFn>
```

**Location:** `hf_functions.rs:128`

---

### FUNCTION: `request_explosion`

**Documentation:**

```
The `RequestExplosion` function (`game.dll+0x13C0A80`), or `None`.
```

**Signature:**

```rust
pub fn request_explosion(&self) -> Option<RequestExplosionFn>
```

**Location:** `hf_functions.rs:133`

---

### FUNCTION: `add_health_fraction`

**Documentation:**

```
The `AddHealthFraction` function (`game.dll+0x91E920`), or `None`.
```

**Signature:**

```rust
pub fn add_health_fraction(&self) -> Option<AddHealthFractionFn>
```

**Location:** `hf_functions.rs:138`

---

### FUNCTION: `restore_zone`

**Documentation:**

```
The `RestoreZone` function (`game.dll+0x65B2D0`), or `None`.
```

**Signature:**

```rust
pub fn restore_zone(&self) -> Option<RestoreZoneFn>
```

**Location:** `hf_functions.rs:143`

---

### FUNCTION: `queue_status_request`

**Documentation:**

```
The `QueueStatusRequest` function (`game.dll+0x129F170`), or `None`.
```

**Signature:**

```rust
pub fn queue_status_request(&self) -> Option<QueueStatusRequestFn>
```

**Location:** `hf_functions.rs:148`

---

### FUNCTION: `set_velocity`

**Documentation:**

```
The `SetVelocity` function (`game.dll+0x4A7550`), or `None`.
```

**Signature:**

```rust
pub fn set_velocity(&self) -> Option<SetVelocityFn>
```

**Location:** `hf_functions.rs:153`

---

### FUNCTION: `fire_projectile`

**Documentation:**

```
The `FireProjectile` function (`game.dll+0x13A8F50`), or `None`.
```

**Signature:**

```rust
pub fn fire_projectile(&self) -> Option<FireProjectileFn>
```

**Location:** `hf_functions.rs:158`

---

### FUNCTION: `hook_consume_damage_event`

**Documentation:**

```
Hooks `ConsumeDamageEvent` with `detour`, at `priority`.

Returns `true` when the hook is in, or will be installed once the
game's code is decoded and verified.

# Safety
`detour` must have the exact signature of
[`ConsumeDamageEventFn`]. `original`, when non-null, must point to
storage the loader may write the original function pointer into.
```

**Signature:**

```rust
pub unsafe fn hook_consume_damage_event( &self, detour: ConsumeDamageEventFn, original: *mut ConsumeDamageEventFn, priority: i32, ) -> bool
```

**Location:** `hf_functions.rs:171`

---

### FUNCTION: `hook_kill_dispatch`

**Documentation:**

```
Hooks `KillDispatch` with `detour`, at `priority`.

# Safety
See [`hook_consume_damage_event`](Self::hook_consume_damage_event).
```

**Signature:**

```rust
pub unsafe fn hook_kill_dispatch( &self, detour: KillDispatchFn, original: *mut KillDispatchFn, priority: i32, ) -> bool
```

**Location:** `hf_functions.rs:191`

---

### FUNCTION: `hook_activate_stratagem_beacon`

**Documentation:**

```
Hooks `ActivateStratagemBeacon` with `detour`, at `priority`.

# Safety
See [`hook_consume_damage_event`](Self::hook_consume_damage_event).
```

**Signature:**

```rust
pub unsafe fn hook_activate_stratagem_beacon( &self, detour: ActivateStratagemBeaconFn, original: *mut ActivateStratagemBeaconFn, priority: i32, ) -> bool
```

**Location:** `hf_functions.rs:211`

---

### FUNCTION: `hook_spawn_entity`

**Documentation:**

```
Hooks `SpawnEntity` with `detour`, at `priority`.

# Safety
See [`hook_consume_damage_event`](Self::hook_consume_damage_event).
```

**Signature:**

```rust
pub unsafe fn hook_spawn_entity( &self, detour: SpawnEntityFn, original: *mut SpawnEntityFn, priority: i32, ) -> bool
```

**Location:** `hf_functions.rs:231`

---

### FUNCTION: `hook_request_explosion`

**Documentation:**

```
Hooks `RequestExplosion` with `detour`, at `priority`.

# Safety
See [`hook_consume_damage_event`](Self::hook_consume_damage_event).
```

**Signature:**

```rust
pub unsafe fn hook_request_explosion( &self, detour: RequestExplosionFn, original: *mut RequestExplosionFn, priority: i32, ) -> bool
```

**Location:** `hf_functions.rs:251`

---

## File: `hf_globals.rs`

### FUNCTION: `as_ptr`

**Documentation:**

```
The game-owned object this handle reads.

It is the loader's pointer, not a copy: it is live only on the
game thread, and only until the game remakes the object.
```

**Signature:**

```rust
pub fn as_ptr(&self) -> *mut c_void
```

**Location:** `hf_globals.rs:121`

---

### FUNCTION: `state`

**Documentation:**

```
The game's state now.
```

**Signature:**

```rust
pub fn state(&self) -> Option<GameState>
```

**Location:** `hf_globals.rs:165`

---

### FUNCTION: `wwise_world`

**Documentation:**

```
The game's Wwise world, or `None`.
```

**Signature:**

```rust
pub fn wwise_world(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:172`

---

### FUNCTION: `level`

**Documentation:**

```
The mission's level (the level generator), or `None` outside a mission.
```

**Signature:**

```rust
pub fn level(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:177`

---

### FUNCTION: `mode`

**Documentation:**

```
The mode: 1 in a mission.
```

**Signature:**

```rust
pub fn mode(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:189`

---

### FUNCTION: `in_mission`

**Documentation:**

```
Whether the game is in a mission.
```

**Signature:**

```rust
pub fn in_mission(&self) -> Option<bool>
```

**Location:** `hf_globals.rs:194`

---

### FUNCTION: `mission`

**Documentation:**

```
The mission's data, or `None` when there is no mission.
```

**Signature:**

```rust
pub fn mission(&self) -> Option<Mission<'a>>
```

**Location:** `hf_globals.rs:199`

---

### STRUCT: `Mission`

**Documentation:**

```
The mission's data, from [`GameMode::mission`].
```

**Signature:**

```rust
pub struct Mission<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:208`

---

### FUNCTION: `is_host`

**Documentation:**

```
Whether this machine hosts the mission.

Bit 0 of the mission's `+0x14` is set on the host.
```

**Signature:**

```rust
pub fn is_host(&self) -> Option<bool>
```

**Location:** `hf_globals.rs:214`

---

### FUNCTION: `entity`

**Documentation:**

```
The game mode's entity.
```

**Signature:**

```rust
pub fn entity(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:219`

---

### FUNCTION: `as_ptr`

**Documentation:**

```
The game-owned mission data this handle reads.
```

**Signature:**

```rust
pub fn as_ptr(&self) -> *mut c_void
```

**Location:** `hf_globals.rs:224`

---

### FUNCTION: `count`

**Documentation:**

```
The number of players in the session (at most 4).
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:256`

---

### FUNCTION: `slot`

**Documentation:**

```
The player in slot `index`, or `None` when the slot is empty.
```

**Signature:**

```rust
pub fn slot(&self, index: u32) -> Option<Player<'a>>
```

**Location:** `hf_globals.rs:263`

---

### FUNCTION: `players`

**Documentation:**

```
The players in the session, in slot order.
```

**Signature:**

```rust
pub fn players(&self) -> impl Iterator<Item = Player<'a>> + use<'a>
```

**Location:** `hf_globals.rs:271`

---

### STRUCT: `Player`

**Documentation:**

```
One slot of [`PlayerManager`].
```

**Signature:**

```rust
pub struct Player<'a>
```

**Location:** `hf_globals.rs:280`

---

### FUNCTION: `peer`

**Documentation:**

```
The player's peer id, the stable way to tell players apart.
```

**Signature:**

```rust
pub fn peer(&self) -> Option<u64>
```

**Location:** `hf_globals.rs:298`

---

### FUNCTION: `lifecycle`

**Documentation:**

```
The player's lifecycle.
```

**Signature:**

```rust
pub fn lifecycle(&self) -> Option<PlayerLifecycle>
```

**Location:** `hf_globals.rs:303`

---

### FUNCTION: `entity`

**Documentation:**

```
The player's player entity.
```

**Signature:**

```rust
pub fn entity(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:310`

---

### FUNCTION: `network_id`

**Documentation:**

```
The player's Helldiver's network id.
```

**Signature:**

```rust
pub fn network_id(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:319`

---

### FUNCTION: `peer`

**Documentation:**

```
This machine's player's peer id, as in [`Player::peer`].
```

**Signature:**

```rust
pub fn peer(&self) -> Option<u64>
```

**Location:** `hf_globals.rs:332`

---

### FUNCTION: `host_peer`

**Documentation:**

```
The game's host's peer id (it changes with a host migration).
```

**Signature:**

```rust
pub fn host_peer(&self) -> Option<u64>
```

**Location:** `hf_globals.rs:337`

---

### FUNCTION: `component_tables`

**Documentation:**

```
Component table 0; table `c`'s pointer is at `+8 c`.
```

**Signature:**

```rust
pub fn component_tables(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:358`

---

### FUNCTION: `entity_deltas`

**Documentation:**

```
The entity deltas a weapon's chosen attachments key into.
```

**Signature:**

```rust
pub fn entity_deltas(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:364`

---

### FUNCTION: `entity_map`

**Documentation:**

```
The entity map: 4096 rows, from entity % 4096.
```

**Signature:**

```rust
pub fn entity_map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:370`

---

### FUNCTION: `short_ids`

**Documentation:**

```
The short ids: sorted `{u32 short id, u32 map row}`.
```

**Signature:**

```rust
pub fn short_ids(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:375`

---

### FUNCTION: `network_object`

**Documentation:**

```
The network object in `slot`, whose `slot` comes from the manager's
network-id map.
```

**Signature:**

```rust
pub fn network_object(&self, slot: u32) -> NetworkObject<'a>
```

**Location:** `hf_globals.rs:381`

---

### STRUCT: `NetworkObject`

**Documentation:**

```
One entry of [`EntityManager`]'s network objects.
```

**Signature:**

```rust
pub struct NetworkObject<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:391`

---

### FUNCTION: `entity`

**Documentation:**

```
The entity this network object names.
```

**Signature:**

```rust
pub fn entity(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:395`

---

### FUNCTION: `count`

**Documentation:**

```
The number of indexes in use.
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:416`

---

### FUNCTION: `descriptor`

**Documentation:**

```
The descriptor of index `index`, which names its entity.
```

**Signature:**

```rust
pub fn descriptor(&self, index: u32) -> Option<HealthDescriptor<'a>>
```

**Location:** `hf_globals.rs:445`

---

### FUNCTION: `health`

**Documentation:**

```
The health of index `index`.
```

**Signature:**

```rust
pub fn health(&self, index: u32) -> Option<i32>
```

**Location:** `hf_globals.rs:455`

---

### FUNCTION: `life`

**Documentation:**

```
The life of index `index`.
```

**Signature:**

```rust
pub fn life(&self, index: u32) -> Option<HealthLife>
```

**Location:** `hf_globals.rs:463`

---

### FUNCTION: `max_health`

**Documentation:**

```
The maximum health of index `index`.
```

**Signature:**

```rust
pub fn max_health(&self, index: u32) -> Option<i32>
```

**Location:** `hf_globals.rs:472`

---

### STRUCT: `HealthDescriptor`

**Documentation:**

```
An entity named by a [`HealthManager`] descriptor.
```

**Signature:**

```rust
pub struct HealthDescriptor<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:482`

---

### FUNCTION: `resource`

**Documentation:**

```
The entity's resource id.
```

**Signature:**

```rust
pub fn resource(&self) -> Option<u64>
```

**Location:** `hf_globals.rs:486`

---

### FUNCTION: `entity`

**Documentation:**

```
The entity.
```

**Signature:**

```rust
pub fn entity(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:491`

---

### FUNCTION: `unit`

**Documentation:**

```
The entity's unit.
```

**Signature:**

```rust
pub fn unit(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:496`

---

### FUNCTION: `network_id`

**Documentation:**

```
The entity's network id.
```

**Signature:**

```rust
pub fn network_id(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:501`

---

### FUNCTION: `owned_here`

**Documentation:**

```
Whether this machine owns the entity (bit 0 of `+0x14`).
```

**Signature:**

```rust
pub fn owned_here(&self) -> Option<bool>
```

**Location:** `hf_globals.rs:506`

---

### FUNCTION: `count`

**Documentation:**

```
The number of indexes in use.
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:540`

---

### FUNCTION: `positions`

**Documentation:**

```
The positions `MoveObject` writes, 0xA4 bytes per index (three floats
at the start).
```

**Signature:**

```rust
pub fn positions(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:560`

---

### FUNCTION: `sources`

**Documentation:**

```
The positions motion starts from each frame, 0x2C bytes per index
(three floats).
```

**Signature:**

```rust
pub fn sources(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:566`

---

### FUNCTION: `entity`

**Documentation:**

```
The entity of index `index`.
```

**Signature:**

```rust
pub fn entity(&self, index: u32) -> Option<u32>
```

**Location:** `hf_globals.rs:580`

---

### FUNCTION: `is_live`

**Documentation:**

```
Whether index `index` is live (bit 0 of its descriptor's `+0x14`).
```

**Signature:**

```rust
pub fn is_live(&self, index: u32) -> Option<bool>
```

**Location:** `hf_globals.rs:585`

---

### FUNCTION: `velocity`

**Documentation:**

```
The velocity of index `index`, in metres per second.
```

**Signature:**

```rust
pub fn velocity(&self, index: u32) -> Option<[f32
```

**Location:** `hf_globals.rs:592`

---

### FUNCTION: `count`

**Documentation:**

```
The number of requests queued (256 at most: `RequestExplosion` refuses
more).
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:607`

---

### FUNCTION: `is_running`

**Documentation:**

```
Whether projectiles run now (in a mission).
```

**Signature:**

```rust
pub fn is_running(&self) -> Option<bool>
```

**Location:** `hf_globals.rs:620`

---

### FUNCTION: `damage_count`

**Documentation:**

```
The damage requests queued (4096 at most).
```

**Signature:**

```rust
pub fn damage_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:635`

---

### FUNCTION: `status_count`

**Documentation:**

```
The status requests queued (4096 at most).
```

**Signature:**

```rust
pub fn status_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:640`

---

### FUNCTION: `record`

**Documentation:**

```
The stat record of `index`, whose `index` comes from the manager's map
of player entities to indexes.
```

**Signature:**

```rust
pub fn record(&self, index: u32) -> ScoreRecord<'a>
```

**Location:** `hf_globals.rs:662`

---

### STRUCT: `ScoreRecord`

**Documentation:**

```
One player's stat record in [`ScoreManager`].
```

**Signature:**

```rust
pub struct ScoreRecord<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:672`

---

### FUNCTION: `sources`

**Documentation:**

```
The record's 64 source blocks, or `None` before the game fills them.
```

**Signature:**

```rust
pub fn sources(&self) -> Option<ScoreSources<'a>>
```

**Location:** `hf_globals.rs:679`

---

### FUNCTION: `as_ptr`

**Documentation:**

```
The record's data, as the game owns it.
```

**Signature:**

```rust
pub fn as_ptr(&self) -> *mut c_void
```

**Location:** `hf_globals.rs:686`

---

### STRUCT: `ScoreSources`

**Documentation:**

```
The source blocks of a [`ScoreRecord`].
```

**Signature:**

```rust
pub struct ScoreSources<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:693`

---

### FUNCTION: `get`

**Documentation:**

```
Source block `index` (fewer than [`COUNT`](Self::COUNT)).
```

**Signature:**

```rust
pub fn get(&self, index: usize) -> Option<ScoreSource<'a>>
```

**Location:** `hf_globals.rs:700`

---

### FUNCTION: `as_ptr`

**Documentation:**

```
The blocks' data, as the game owns it.
```

**Signature:**

```rust
pub fn as_ptr(&self) -> *mut c_void
```

**Location:** `hf_globals.rs:705`

---

### STRUCT: `ScoreSource`

**Documentation:**

```
One source block of a [`ScoreRecord`]: a resource and 16 stat entries
(`HF_STAT_*`).
```

**Signature:**

```rust
pub struct ScoreSource<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:713`

---

### FUNCTION: `as_ptr`

**Documentation:**

```
The block's data, as the game owns it.
```

**Signature:**

```rust
pub fn as_ptr(&self) -> *mut c_void
```

**Location:** `hf_globals.rs:717`

---

### FUNCTION: `slots`

**Documentation:**

```
The instances' slots, or `None` before the game makes them.
```

**Signature:**

```rust
pub fn slots(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:731`

---

### FUNCTION: `hand`

**Documentation:**

```
Slot 0 (the instance's hand) of `instance`.
```

**Signature:**

```rust
pub fn hand(&self, instance: u32) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:736`

---

### FUNCTION: `records`

**Documentation:**

```
The inventory records, or `None` before the game makes them.
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:777`

---

### FUNCTION: `record`

**Documentation:**

```
Record `index` of an entity, whose `index` comes from the manager's map
of entities to records.
```

**Signature:**

```rust
pub fn record(&self, index: u32) -> Option<InventoryRecord<'a>>
```

**Location:** `hf_globals.rs:783`

---

### STRUCT: `InventoryRecord`

**Documentation:**

```
One inventory record in [`InventoryManager`].
```

**Signature:**

```rust
pub struct InventoryRecord<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:795`

---

### FUNCTION: `selection`

**Documentation:**

```
The inventory selection.
```

**Signature:**

```rust
pub fn selection(&self) -> Option<InventorySelection>
```

**Location:** `hf_globals.rs:801`

---

### FUNCTION: `index`

**Documentation:**

```
The destructible index's holder, or `None`.
```

**Signature:**

```rust
pub fn index(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:818`

---

### FUNCTION: `count`

**Documentation:**

```
The number of destructibles.
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:823`

---

### FUNCTION: `descriptor`

**Documentation:**

```
The descriptor pointer of destructible `index`.
```

**Signature:**

```rust
pub fn descriptor(&self, index: u32) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:832`

---

### FUNCTION: `world_index`

**Documentation:**

```
The world index of destructible `index`.
```

**Signature:**

```rust
pub fn world_index(&self, index: u32) -> Option<u32>
```

**Location:** `hf_globals.rs:840`

---

### FUNCTION: `slots`

**Documentation:**

```
The record map's slots (0x8000 inline at `+0xC5F48`).
```

**Signature:**

```rust
pub fn slots(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:861`

---

### FUNCTION: `slot_count`

**Documentation:**

```
The record map's slot count (a power of two; mask it with count - 1).
```

**Signature:**

```rust
pub fn slot_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:866`

---

### FUNCTION: `empty_key`

**Documentation:**

```
The record map's empty key.
```

**Signature:**

```rust
pub fn empty_key(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:872`

---

### FUNCTION: `record`

**Documentation:**

```
The record of `world_index`, which must be one of
[`Destructibles::world_index`]'s values.
```

**Signature:**

```rust
pub fn record(&self, world_index: u32) -> DestructionRecord<'a>
```

**Location:** `hf_globals.rs:878`

---

### STRUCT: `DestructionRecord`

**Documentation:**

```
One destructible's state in [`DestructionRecords`].
```

**Signature:**

```rust
pub struct DestructionRecord<'a>(Memory<'a>)
```

**Location:** `hf_globals.rs:888`

---

### FUNCTION: `unit`

**Documentation:**

```
The destructible's unit.
```

**Signature:**

```rust
pub fn unit(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:896`

---

### FUNCTION: `stage`

**Documentation:**

```
The destructible's destruction stage.
```

**Signature:**

```rust
pub fn stage(&self) -> Option<u8>
```

**Location:** `hf_globals.rs:901`

---

### FUNCTION: `registered`

**Documentation:**

```
Whether the destructible is registered (bit 0 of `+0x8`).
```

**Signature:**

```rust
pub fn registered(&self) -> Option<bool>
```

**Location:** `hf_globals.rs:906`

---

### FUNCTION: `game`

**Documentation:**

```
The Game (`game.dll+0x3326340`), or `None` when the game has not made
it yet.
```

**Signature:**

```rust
pub fn game(&self) -> Option<Game<'_>>
```

**Location:** `hf_globals.rs:946`

---

### FUNCTION: `game_mode`

**Documentation:**

```
The game mode (`game.dll+0x33266A0`), or `None` when there is none.
```

**Signature:**

```rust
pub fn game_mode(&self) -> Option<GameMode<'_>>
```

**Location:** `hf_globals.rs:951`

---

### FUNCTION: `player_manager`

**Documentation:**

```
The players of the session (`game.dll+0x3326468`), or `None`.
```

**Signature:**

```rust
pub fn player_manager(&self) -> Option<PlayerManager<'_>>
```

**Location:** `hf_globals.rs:956`

---

### FUNCTION: `local_user`

**Documentation:**

```
This machine's user (`game.dll+0x347CEF0`), or `None`.
```

**Signature:**

```rust
pub fn local_user(&self) -> Option<LocalUser<'_>>
```

**Location:** `hf_globals.rs:964`

---

### FUNCTION: `entity_manager`

**Documentation:**

```
The entities of this machine's world (`game.dll+0x346BF98`), or `None`.
```

**Signature:**

```rust
pub fn entity_manager(&self) -> Option<EntityManager<'_>>
```

**Location:** `hf_globals.rs:969`

---

### FUNCTION: `health_manager`

**Documentation:**

```
Every entity's health (`game.dll+0x3326688`), or `None`.
```

**Signature:**

```rust
pub fn health_manager(&self) -> Option<HealthManager<'_>>
```

**Location:** `hf_globals.rs:977`

---

### FUNCTION: `motion_manager`

**Documentation:**

```
The entities that move (`game.dll+0x3326558`), or `None`.
```

**Signature:**

```rust
pub fn motion_manager(&self) -> Option<MotionManager<'_>>
```

**Location:** `hf_globals.rs:985`

---

### FUNCTION: `explosion_queue`

**Documentation:**

```
The explosion requests of this frame (`game.dll+0x346D558`), or `None`.
```

**Signature:**

```rust
pub fn explosion_queue(&self) -> Option<ExplosionQueue<'_>>
```

**Location:** `hf_globals.rs:993`

---

### FUNCTION: `projectile_system`

**Documentation:**

```
The projectiles in flight (`game.dll+0x347CEA8`), or `None`.
```

**Signature:**

```rust
pub fn projectile_system(&self) -> Option<ProjectileSystem<'_>>
```

**Location:** `hf_globals.rs:1001`

---

### FUNCTION: `combat_queues`

**Documentation:**

```
This frame's damage and status requests (`game.dll+0x347CF38`), or
`None`.
```

**Signature:**

```rust
pub fn combat_queues(&self) -> Option<CombatQueues<'_>>
```

**Location:** `hf_globals.rs:1010`

---

### FUNCTION: `score_manager`

**Documentation:**

```
The players' mission stats (`game.dll+0x3326AE0`), or `None`.
```

**Signature:**

```rust
pub fn score_manager(&self) -> Option<ScoreManager<'_>>
```

**Location:** `hf_globals.rs:1015`

---

### FUNCTION: `wielder_manager`

**Documentation:**

```
What entities hold (`game.dll+0x3326420`), or `None`.
```

**Signature:**

```rust
pub fn wielder_manager(&self) -> Option<WielderManager<'_>>
```

**Location:** `hf_globals.rs:1020`

---

### FUNCTION: `inventory_manager`

**Documentation:**

```
The Helldivers' inventories (`game.dll+0x3326738`), or `None`.
```

**Signature:**

```rust
pub fn inventory_manager(&self) -> Option<InventoryManager<'_>>
```

**Location:** `hf_globals.rs:1028`

---

### FUNCTION: `destructibles`

**Documentation:**

```
The world's destructible objects (`game.dll+0x3326550`), or `None`.
```

**Signature:**

```rust
pub fn destructibles(&self) -> Option<Destructibles<'_>>
```

**Location:** `hf_globals.rs:1036`

---

### FUNCTION: `destruction_records`

**Documentation:**

```
The destruction state of the world's destructibles
(`game.dll+0x346D528`), or `None`.
```

**Signature:**

```rust
pub fn destruction_records(&self) -> Option<DestructionRecords<'_>>
```

**Location:** `hf_globals.rs:1045`

---

### FUNCTION: `amounts`

**Documentation:**

```
`+0x50` 8 bytes per deposit: +0 the supplies left (u32)
```

**Signature:**

```rust
pub fn amounts(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1063`

---

### FUNCTION: `definitions`

**Documentation:**

```
`+0xA0` the overriding definitions, 0x98 bytes each (+0x24 the self-use ability: 2629 for
the B-1 Supply Pack)
```

**Signature:**

```rust
pub fn definitions(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1069`

---

### FUNCTION: `simulated`

**Documentation:**

```
`+0x70` avatars simulated on this machine: they take the first indexes, and AvatarUpdate
runs only those
```

**Signature:**

```rust
pub fn simulated(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1091`

---

### FUNCTION: `simulated`

**Documentation:**

```
`+0x70` avatars simulated on this machine: they take the first indexes, and AvatarUpdate
runs only those
```

**Signature:**

```rust
pub fn simulated(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1106`

---

### FUNCTION: `wielders`

**Documentation:**

```
`+0x38` the wielder of each index (u32 entity each)
```

**Signature:**

```rust
pub fn wielders(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1120`

---

### FUNCTION: `masks`

**Documentation:**

```
`+0x12078` the faction mask of each index (u32 each; bit 0 the Helldivers' side)
```

**Signature:**

```rust
pub fn masks(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1134`

---

### FUNCTION: `handles`

**Documentation:**

```
`+0x58` a pointer per index: +8 the entity (u32), +0x10 its network handle (0x7FFF: none)
```

**Signature:**

```rust
pub fn handles(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1148`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x60` the behaviour records, 0x1F8 bytes each; P (record + 8) is a behaviour's state, P+0
its stage
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1154`

---

### FUNCTION: `tags`

**Documentation:**

```
`+0x38` the tag word of each index (u64 each): 0x10000000 its kills credited to no one, bit
35 never targeted
```

**Signature:**

```rust
pub fn tags(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1169`

---

### FUNCTION: `now`

**Documentation:**

```
`+0x18` now, in microseconds
```

**Signature:**

```rust
pub fn now(&self) -> Option<u64>
```

**Location:** `hf_globals.rs:1183`

---

### FUNCTION: `application`

**Documentation:**

```
`+0x10` the Application functions (helldivers2.exe+0x27C9E60): +0x3E8 the text of an id,
const char* (u32 id), which HellForge points at its own to answer mod texts; +0x378 the
resource manager's lock (ResourceOverride)
```

**Signature:**

```rust
pub fn application(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1201`

---

### FUNCTION: `unit`

**Documentation:**

```
`+0x18` the Unit functions (helldivers2.exe+0x27C8F10): +0x88 a node's world position (unit,
node), +0x748 the unit object for a handle (jumps to UnitFromHandle)
```

**Signature:**

```rust
pub fn unit(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1207`

---

### FUNCTION: `actor_by_name`

**Documentation:**

```
`+0x10` UnitActorByName (helldivers2.exe 0x799DE0): (unit, actor name hash, NULL) -> the
actor, 0xFFFFFFFF none
```

**Signature:**

```rust
pub fn actor_by_name(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1222`

---

### FUNCTION: `post`

**Documentation:**

```
`+0x338` posts a sound: (world, event, game object, flags)
```

**Signature:**

```rust
pub fn post(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1238`

---

### FUNCTION: `unit_source`

**Documentation:**

```
`+0x590` the source on a unit's node: (world, unit, node)
```

**Signature:**

```rust
pub fn unit_source(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1243`

---

### FUNCTION: `source_object`

**Documentation:**

```
`+0x5A0` a source's game object: (world, source), -1 when the source is gone
```

**Signature:**

```rust
pub fn source_object(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1248`

---

### FUNCTION: `descriptors`

**Documentation:**

```
`+0x38` a descriptor pointer per index (LinkerRecord's argument)
```

**Signature:**

```rust
pub fn descriptors(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1272`

---

### FUNCTION: `copy_count`

**Documentation:**

```
`+0x90` record copies in use
```

**Signature:**

```rust
pub fn copy_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1278`

---

### FUNCTION: `copies`

**Documentation:**

```
`+0x98` the record copies, 12 bytes each
```

**Signature:**

```rust
pub fn copies(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1283`

---

### FUNCTION: `rows`

**Documentation:**

```
`+0x48` 0xC0 bytes per index: +0x48 the missile's position (3 floats)
```

**Signature:**

```rust
pub fn rows(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1298`

---

### FUNCTION: `instances`

**Documentation:**

```
`+0x50` 0x38 bytes per index: +8 its remote's network handle, +0xC its guidance target,
+0x35 engine byte, +0x36 launched byte
```

**Signature:**

```rust
pub fn instances(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1305`

---

### FUNCTION: `instances`

**Documentation:**

```
`+0x58` 0x38 bytes per index: +0x2C the marked point (3 floats)
```

**Signature:**

```rust
pub fn instances(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1320`

---

### FUNCTION: `on`

**Documentation:**

```
`+0x60` a byte per index: the laser on
```

**Signature:**

```rust
pub fn on(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1326`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x40` 48 bytes per index: +4 the owner entity
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1357`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x40` 48 bytes per index: +4 the owner entity
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1372`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x48` 6 u32 per index: the mounted children 0 to 4 first
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1401`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x60` 0x20 bytes per index: +0 the anchor
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1415`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x50` the perceiver records, 0x13F8 bytes each
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1430`

---

### FUNCTION: `hash`

**Documentation:**

```
`+0x20` the hash of the entities that have an instance (8-byte rows: entity, instance index)
```

**Signature:**

```rust
pub fn hash(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1462`

---

### FUNCTION: `descriptors`

**Documentation:**

```
`+0x38` each instance's entity descriptor (8 bytes each: +0 type, +8 entity)
```

**Signature:**

```rust
pub fn descriptors(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1467`

---

### FUNCTION: `live`

**Documentation:**

```
`+0x50` each instance's live row, 12 bytes: +0 spare magazines (network field 0xEC64918B),
+4 rounds in the magazine (MagazineRounds returns it)
```

**Signature:**

```rust
pub fn live(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1474`

---

### FUNCTION: `hash`

**Documentation:**

```
`+0x20` the hash of the entities that have an instance (8-byte rows: entity, instance index)
```

**Signature:**

```rust
pub fn hash(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1489`

---

### FUNCTION: `descriptors`

**Documentation:**

```
`+0x38` each instance's entity descriptor (8 bytes each: +0 type, +8 entity)
```

**Signature:**

```rust
pub fn descriptors(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1494`

---

### FUNCTION: `live`

**Documentation:**

```
`+0x50` each instance's live row, 12 bytes: +0 spare magazines (network field 0xEC64918B),
+4 rounds in the magazine (MagazineRounds returns it)
```

**Signature:**

```rust
pub fn live(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1501`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x178` the targeting records, 0xD0 bytes each
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1515`

---

### FUNCTION: `network`

**Documentation:**

```
`+0x180` their network blocks, 0x18 bytes each
```

**Signature:**

```rust
pub fn network(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1520`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x30` the map's entries, 8 bytes each
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1535`

---

### FUNCTION: `capacity`

**Documentation:**

```
`+0x38` the map's entries
```

**Signature:**

```rust
pub fn capacity(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1540`

---

### FUNCTION: `empty`

**Documentation:**

```
`+0x3C` the key of an empty entry
```

**Signature:**

```rust
pub fn empty(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1545`

---

### FUNCTION: `bindings`

**Documentation:**

```
`+0x48` a binding pointer per index (ShieldRecord's argument)
```

**Signature:**

```rust
pub fn bindings(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1550`

---

### FUNCTION: `rows`

**Documentation:**

```
`+0x50` 0x88 bytes per index: +0 the physics handle
```

**Signature:**

```rust
pub fn rows(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1555`

---

### FUNCTION: `live`

**Documentation:**

```
`+0x58` 0x14 bytes per index: +2 broken (u8), +4 health
```

**Signature:**

```rust
pub fn live(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1560`

---

### FUNCTION: `kits`

**Documentation:**

```
`+0x0` the armor kits (a kit row's +0x1C its passive)
```

**Signature:**

```rust
pub fn kits(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1577`

---

### FUNCTION: `kit_count`

**Documentation:**

```
`+0x8` the kits
```

**Signature:**

```rust
pub fn kit_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1582`

---

### FUNCTION: `passives`

**Documentation:**

```
`+0x20` pointers to the passive rows (0x34 bytes each), by slot
```

**Signature:**

```rust
pub fn passives(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1587`

---

### FUNCTION: `passive_count`

**Documentation:**

```
`+0x28` the passive rows (32)
```

**Signature:**

```rust
pub fn passive_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1593`

---

### FUNCTION: `record_count`

**Documentation:**

```
`+0x8E8` records in use (at most 4, one a player)
```

**Signature:**

```rust
pub fn record_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1599`

---

### FUNCTION: `kits`

**Documentation:**

```
`+0x0` the armor kits (a kit row's +0x1C its passive)
```

**Signature:**

```rust
pub fn kits(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1615`

---

### FUNCTION: `kit_count`

**Documentation:**

```
`+0x8` the kits
```

**Signature:**

```rust
pub fn kit_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1620`

---

### FUNCTION: `passives`

**Documentation:**

```
`+0x20` pointers to the passive rows (0x34 bytes each), by slot
```

**Signature:**

```rust
pub fn passives(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1625`

---

### FUNCTION: `passive_count`

**Documentation:**

```
`+0x28` the passive rows (32)
```

**Signature:**

```rust
pub fn passive_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1631`

---

### FUNCTION: `record_count`

**Documentation:**

```
`+0x8E8` records in use (at most 4, one a player)
```

**Signature:**

```rust
pub fn record_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1637`

---

### FUNCTION: `blocks`

**Documentation:**

```
`+0x60` 0x1C bytes per index: +0 shells a salvo, +4 salvos, +8 the target, +0x14 heading,
+0x18 seed
```

**Signature:**

```rust
pub fn blocks(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1654`

---

### FUNCTION: `bought_count`

**Documentation:**

```
`+0xD8A58` warbond items purchased (5280 at most), their ids following
```

**Signature:**

```rust
pub fn bought_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1674`

---

### FUNCTION: `login`

**Documentation:**

```
`+0xDDCF8` the login's state: 12 once logged in
```

**Signature:**

```rust
pub fn login(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1679`

---

### FUNCTION: `pending_buy`

**Documentation:**

```
`+0x17799D8` nonzero while a warbond buy waits for its reply
```

**Signature:**

```rust
pub fn pending_buy(&self) -> Option<u8>
```

**Location:** `hf_globals.rs:1684`

---

### FUNCTION: `pending_item`

**Documentation:**

```
`+0x17799DC` the pending buy's seasonPassItemId
```

**Signature:**

```rust
pub fn pending_item(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1689`

---

### FUNCTION: `bought_count`

**Documentation:**

```
`+0xD8A58` warbond items purchased (5280 at most), their ids following
```

**Signature:**

```rust
pub fn bought_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1704`

---

### FUNCTION: `login`

**Documentation:**

```
`+0xDDCF8` the login's state: 12 once logged in
```

**Signature:**

```rust
pub fn login(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1709`

---

### FUNCTION: `pending_buy`

**Documentation:**

```
`+0x17799D8` nonzero while a warbond buy waits for its reply
```

**Signature:**

```rust
pub fn pending_buy(&self) -> Option<u8>
```

**Location:** `hf_globals.rs:1714`

---

### FUNCTION: `pending_item`

**Documentation:**

```
`+0x17799DC` the pending buy's seasonPassItemId
```

**Signature:**

```rust
pub fn pending_item(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1719`

---

### FUNCTION: `count`

**Documentation:**

```
`+0x2D200` records in use
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1737`

---

### FUNCTION: `left_count`

**Documentation:**

```
`+0x2FD0C` loadouts kept for players who left
```

**Signature:**

```rust
pub fn left_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1742`

---

### FUNCTION: `primary`

**Documentation:**

```
`+0x40` the primary weapon's loadout id
```

**Signature:**

```rust
pub fn primary(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1757`

---

### FUNCTION: `secondary`

**Documentation:**

```
`+0x44` the secondary weapon's loadout id
```

**Signature:**

```rust
pub fn secondary(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1762`

---

### FUNCTION: `throwable`

**Documentation:**

```
`+0x48` the throwable's loadout id
```

**Signature:**

```rust
pub fn throwable(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1767`

---

### FUNCTION: `presenter`

**Documentation:**

```
`+0x4294` the menu presenter open (14 the loadout screen)
```

**Signature:**

```rust
pub fn presenter(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1783`

---

### FUNCTION: `depth`

**Documentation:**

```
`+0x42B0` states on the stack (1 to 5)
```

**Signature:**

```rust
pub fn depth(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1788`

---

### FUNCTION: `presenter`

**Documentation:**

```
`+0x4294` the menu presenter open (14 the loadout screen)
```

**Signature:**

```rust
pub fn presenter(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1802`

---

### FUNCTION: `depth`

**Documentation:**

```
`+0x42B0` states on the stack (1 to 5)
```

**Signature:**

```rust
pub fn depth(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1807`

---

### FUNCTION: `top`

**Documentation:**

```
`+0x0` the menu on top (11 the loadout screen)
```

**Signature:**

```rust
pub fn top(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1821`

---

### FUNCTION: `starts`

**Documentation:**

```
`+0x1B24` type 0's first entry; type t's at +4 t
```

**Signature:**

```rust
pub fn starts(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1838`

---

### FUNCTION: `counts`

**Documentation:**

```
`+0x1B40` type 0's entries; type t's at +4 t
```

**Signature:**

```rust
pub fn counts(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1843`

---

### FUNCTION: `active_card`

**Documentation:**

```
`+0x2B38` the card being generated (0xFFFFFFFF none)
```

**Signature:**

```rust
pub fn active_card(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1860`

---

### FUNCTION: `phase`

**Documentation:**

```
`+0x2B58` the active card's phase
```

**Signature:**

```rust
pub fn phase(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1865`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x0` the reference map's entries
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1880`

---

### FUNCTION: `capacity`

**Documentation:**

```
`+0x8` the map's entries
```

**Signature:**

```rust
pub fn capacity(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1885`

---

### FUNCTION: `instance_count`

**Documentation:**

```
`+0x24` objective instances in the mission
```

**Signature:**

```rust
pub fn instance_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1927`

---

### FUNCTION: `level`

**Documentation:**

```
`+0x650` the mission's level (lg): its difficulty level at +0xF9 (u8)
```

**Signature:**

```rust
pub fn level(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1944`

---

### FUNCTION: `timer_count`

**Documentation:**

```
`+0x67C` the mission's timers (hf->freeze_mission_timer needs 1)
```

**Signature:**

```rust
pub fn timer_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1949`

---

### FUNCTION: `director`

**Documentation:**

```
`+0x6B0` the timer's director: +8 the game mode's entity (u32)
```

**Signature:**

```rust
pub fn director(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:1954`

---

### FUNCTION: `guard_compositions`

**Documentation:**

```
`+0x51884` the compiled map guard (outpost) compositions, family 3; their rows inline from
+0x41138
```

**Signature:**

```rust
pub fn guard_compositions(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1960`

---

### FUNCTION: `reinforcement_compositions`

**Documentation:**

```
`+0x5188C` the compiled reinforcement compositions, family 4; their rows inline from
+0x432F8 (PickReinforcementComposition reads them)
```

**Signature:**

```rust
pub fn reinforcement_compositions(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:1967`

---

### FUNCTION: `guard_budget`

**Documentation:**

```
`+0x518B4` the outposts' guard budget, which the map guards spend
```

**Signature:**

```rust
pub fn guard_budget(&self) -> Option<f32>
```

**Location:** `hf_globals.rs:1973`

---

### FUNCTION: `countdown_left`

**Documentation:**

```
`+0x51948` the mission countdown left, s
```

**Signature:**

```rust
pub fn countdown_left(&self) -> Option<f32>
```

**Location:** `hf_globals.rs:1978`

---

### FUNCTION: `expired`

**Documentation:**

```
`+0x5194C` set once the timer has run out
```

**Signature:**

```rust
pub fn expired(&self) -> Option<u8>
```

**Location:** `hf_globals.rs:1983`

---

### FUNCTION: `paused`

**Documentation:**

```
`+0x5194E` 1 while the timer is paused
```

**Signature:**

```rust
pub fn paused(&self) -> Option<u8>
```

**Location:** `hf_globals.rs:1988`

---

### FUNCTION: `level`

**Documentation:**

```
`+0x650` the mission's level (lg): its difficulty level at +0xF9 (u8)
```

**Signature:**

```rust
pub fn level(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2003`

---

### FUNCTION: `timer_count`

**Documentation:**

```
`+0x67C` the mission's timers (hf->freeze_mission_timer needs 1)
```

**Signature:**

```rust
pub fn timer_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2008`

---

### FUNCTION: `director`

**Documentation:**

```
`+0x6B0` the timer's director: +8 the game mode's entity (u32)
```

**Signature:**

```rust
pub fn director(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2013`

---

### FUNCTION: `guard_compositions`

**Documentation:**

```
`+0x51884` the compiled map guard (outpost) compositions, family 3; their rows inline from
+0x41138
```

**Signature:**

```rust
pub fn guard_compositions(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2019`

---

### FUNCTION: `reinforcement_compositions`

**Documentation:**

```
`+0x5188C` the compiled reinforcement compositions, family 4; their rows inline from
+0x432F8 (PickReinforcementComposition reads them)
```

**Signature:**

```rust
pub fn reinforcement_compositions(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2026`

---

### FUNCTION: `guard_budget`

**Documentation:**

```
`+0x518B4` the outposts' guard budget, which the map guards spend
```

**Signature:**

```rust
pub fn guard_budget(&self) -> Option<f32>
```

**Location:** `hf_globals.rs:2032`

---

### FUNCTION: `countdown_left`

**Documentation:**

```
`+0x51948` the mission countdown left, s
```

**Signature:**

```rust
pub fn countdown_left(&self) -> Option<f32>
```

**Location:** `hf_globals.rs:2037`

---

### FUNCTION: `expired`

**Documentation:**

```
`+0x5194C` set once the timer has run out
```

**Signature:**

```rust
pub fn expired(&self) -> Option<u8>
```

**Location:** `hf_globals.rs:2042`

---

### FUNCTION: `paused`

**Documentation:**

```
`+0x5194E` 1 while the timer is paused
```

**Signature:**

```rust
pub fn paused(&self) -> Option<u8>
```

**Location:** `hf_globals.rs:2047`

---

### FUNCTION: `count`

**Documentation:**

```
`+0xC` outposts
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2070`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x48` the GuardForce records, 0x2B8 bytes each
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2075`

---

### FUNCTION: `objects`

**Documentation:**

```
`+0x88` the units, a pointer each by index
```

**Signature:**

```rust
pub fn objects(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2090`

---

### FUNCTION: `count`

**Documentation:**

```
`+0x98` how many indexes
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2095`

---

### FUNCTION: `generations`

**Documentation:**

```
`+0xA0` a byte per index: its generation (handle >> 22)
```

**Signature:**

```rust
pub fn generations(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2100`

---

### FUNCTION: `overrides`

**Documentation:**

```
`+0x3F8` the resource override store (SetResourceOverride)
```

**Signature:**

```rust
pub fn overrides(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2114`

---

### FUNCTION: `resource_manager`

**Documentation:**

```
`+0x400` the resource manager: +0x208 its package store (+0x80 count, +0x88 packages),
+0x218 its load queue (24-byte entries, head +0x321C, tail +0x3220)
```

**Signature:**

```rust
pub fn resource_manager(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2120`

---

### FUNCTION: `world_count`

**Documentation:**

```
`+0x590` how many worlds
```

**Signature:**

```rust
pub fn world_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2126`

---

### FUNCTION: `worlds`

**Documentation:**

```
`+0x598` the worlds, a pointer each
```

**Signature:**

```rust
pub fn worlds(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2131`

---

### FUNCTION: `config`

**Documentation:**

```
`+0x0` the network configuration: +0x0C the type width, +0x10 field type count, +0x18 field
types, +0x28/+0x40/+0x70 the entity type arrays
```

**Signature:**

```rust
pub fn config(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2146`

---

### FUNCTION: `transport`

**Documentation:**

```
`+0x98` the transport: +0xA0 its connection count, +0xA8 the connections
```

**Signature:**

```rust
pub fn transport(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2151`

---

### FUNCTION: `session`

**Documentation:**

```
`+0xA8` the game session (+0x18 its configuration, +0x4870 its copy of the type width)
```

**Signature:**

```rust
pub fn session(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2156`

---

### FUNCTION: `kept_count`

**Documentation:**

```
`+0xD0` how many peers the game asked to keep
```

**Signature:**

```rust
pub fn kept_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2161`

---

### FUNCTION: `kept`

**Documentation:**

```
`+0xD8` those peers' ids (u64)
```

**Signature:**

```rust
pub fn kept(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2166`

---

### FUNCTION: `config`

**Documentation:**

```
`+0x0` the network configuration (see NetworkManager's config)
```

**Signature:**

```rust
pub fn config(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2181`

---

### FUNCTION: `size`

**Documentation:**

```
`+0x80` how many indexes
```

**Signature:**

```rust
pub fn size(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2195`

---

### FUNCTION: `generations`

**Documentation:**

```
`+0x88` a byte per index: its generation (handle >> 22 & 0xFF)
```

**Signature:**

```rust
pub fn generations(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2200`

---

### FUNCTION: `filter_count`

**Documentation:**

```
`+0xF8` how many collision filters
```

**Signature:**

```rust
pub fn filter_count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2224`

---

### FUNCTION: `filter_names`

**Documentation:**

```
`+0x100` their name hashes (u32 each); a filter's row is its place here
```

**Signature:**

```rust
pub fn filter_names(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2229`

---

### FUNCTION: `matrix`

**Documentation:**

```
`+0x28` the collision matrix's first word: 16 bytes per filter row, a bit per other filter
```

**Signature:**

```rust
pub fn matrix(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2244`

---

### FUNCTION: `matrix`

**Documentation:**

```
`+0x28` the collision matrix's first word: 16 bytes per filter row, a bit per other filter
```

**Signature:**

```rust
pub fn matrix(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2258`

---

### FUNCTION: `max`

**Documentation:**

```
`+0x48` the most instances seen
```

**Signature:**

```rust
pub fn max(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2290`

---

### FUNCTION: `count`

**Documentation:**

```
`+0x50` instances (0 or 1)
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2295`

---

### FUNCTION: `descriptor`

**Documentation:**

```
`+0x80` the instance's entity descriptor
```

**Signature:**

```rust
pub fn descriptor(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2300`

---

### FUNCTION: `kills`

**Documentation:**

```
`+0x14` career kills, the larger of the local and server values
```

**Signature:**

```rust
pub fn kills(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2315`

---

### FUNCTION: `count`

**Documentation:**

```
`+0x18` instances (the world update's loop bound, 0x57201C)
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2396`

---

### FUNCTION: `descriptors`

**Documentation:**

```
`+0x40` each instance's entity descriptor (8 bytes each: +0 type, +8 entity)
```

**Signature:**

```rust
pub fn descriptors(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2401`

---

### FUNCTION: `live`

**Documentation:**

```
`+0x58` each instance's live row, 20 bytes: +0 its own spare rounds (network field
0x9A34C336)
```

**Signature:**

```rust
pub fn live(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2408`

---

### FUNCTION: `count`

**Documentation:**

```
`+0x38` instances (the world update's loop bound, 0x573737)
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2448`

---

### FUNCTION: `count`

**Documentation:**

```
`+0x18` instances (WeaponHeatUpdate's loop bound, 0x764988)
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2463`

---

### FUNCTION: `descriptors`

**Documentation:**

```
`+0x40` each instance's entity descriptor (8 bytes each: +8 entity, +0x14 bit 1 owned by
this machine; WeaponHeatUpdate steps only those)
```

**Signature:**

```rust
pub fn descriptors(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2469`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x28` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2514`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x28` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2531`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x40` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2548`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x38` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2566`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x20` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2583`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x18` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2600`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x156DA0` the entity map's entries, 8 bytes each (entity u32, index u32); the map's
capacity (u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier
0x10 after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2617`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x18` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2634`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x58` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2653`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x28` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2671`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x40` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2689`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x38` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2707`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x20` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2725`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x20` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2743`

---

### FUNCTION: `hover_input`

**Documentation:**

```
`+0x40` 12 bytes per index: the replicated hover input vector
```

**Signature:**

```rust
pub fn hover_input(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2748`

---

### FUNCTION: `flight`

**Documentation:**

```
`+0x48` 76 bytes per index: +0 launch latch, +1 sustain latch, +4 launch elapsed (f32 s), +8
sustain elapsed (f32 s), +0xC launch window (f32 s)
```

**Signature:**

```rust
pub fn flight(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2755`

---

### FUNCTION: `flags`

**Documentation:**

```
`+0x50` 5 bytes per index, replicated: +0 active, +1 sustain, +2 hover launch, +3 mode
toggle, +4 thrusting
```

**Signature:**

```rust
pub fn flags(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2761`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x30` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2779`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x58` 0xFC bytes per index, the jet: +0xC its target index (9 none), +0x10 targets tracked
(<= 8), +0x14 8 target entities, +0x54 aim point (3 f32), +0x68 releases so far, +0x70
attacking (u8), +0x78 jet position (3 f32), +0xD4 velocity (3 f32), +0xE0 speed (f32)
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2786`

---

### FUNCTION: `flight`

**Documentation:**

```
`+0x60` 28 bytes per index: +0 the approach start position, +0xC the target point at the
call (3 f32 each)
```

**Signature:**

```rust
pub fn flight(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2792`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x948` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2810`

---

### FUNCTION: `count`

**Documentation:**

```
`+0xC` squads in use
```

**Signature:**

```rust
pub fn count(&self) -> Option<u32>
```

**Location:** `hf_globals.rs:2827`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x20` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2834`

---

### FUNCTION: `descriptors`

**Documentation:**

```
`+0x38` descriptor pointers by index (+8 the entity)
```

**Signature:**

```rust
pub fn descriptors(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2839`

---

### FUNCTION: `records`

**Documentation:**

```
`+0x40` the squad records, 0x2510 bytes each, by index
```

**Signature:**

```rust
pub fn records(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2845`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x30` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2863`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x28` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2881`

---

### FUNCTION: `map`

**Documentation:**

```
`+0x20` the entity map's entries, 8 bytes each (entity u32, index u32); the map's capacity
(u32) is 8 bytes after this field, its empty key 0xC after it, its hash multiplier 0x10
after it
```

**Signature:**

```rust
pub fn map(&self) -> Option<NonNull<c_void>>
```

**Location:** `hf_globals.rs:2898`

---

### FUNCTION: `deposit_manager`

**Documentation:**

```
The `DepositManager` global (`game.dll+0x33265E8`), or `None`.
```

**Signature:**

```rust
pub fn deposit_manager(&self) -> Option<DepositManager<'_>>
```

**Location:** `hf_globals.rs:2905`

---

### FUNCTION: `avatar_manager`

**Documentation:**

```
The `AvatarManager` global (`game.dll+0x3326D20`), or `None`.
```

**Signature:**

```rust
pub fn avatar_manager(&self) -> Option<AvatarManager<'_>>
```

**Location:** `hf_globals.rs:2913`

---

### FUNCTION: `action_manager`

**Documentation:**

```
The `ActionManager` global, or `None`.
```

**Signature:**

```rust
pub fn action_manager(&self) -> Option<ActionManager<'_>>
```

**Location:** `hf_globals.rs:2921`

---

### FUNCTION: `wieldable_manager`

**Documentation:**

```
The `WieldableManager` global (`game.dll+0x3326730`), or `None`.
```

**Signature:**

```rust
pub fn wieldable_manager(&self) -> Option<WieldableManager<'_>>
```

**Location:** `hf_globals.rs:2929`

---

### FUNCTION: `faction_manager`

**Documentation:**

```
The `FactionManager` global (`game.dll+0x3326CB8`), or `None`.
```

**Signature:**

```rust
pub fn faction_manager(&self) -> Option<FactionManager<'_>>
```

**Location:** `hf_globals.rs:2937`

---

### FUNCTION: `behaviour_manager`

**Documentation:**

```
The `BehaviourManager` global (`game.dll+0x3326740`), or `None`.
```

**Signature:**

```rust
pub fn behaviour_manager(&self) -> Option<BehaviourManager<'_>>
```

**Location:** `hf_globals.rs:2945`

---

### FUNCTION: `tag_manager`

**Documentation:**

```
The `TagManager` global (`game.dll+0x3326430`), or `None`.
```

**Signature:**

```rust
pub fn tag_manager(&self) -> Option<TagManager<'_>>
```

**Location:** `hf_globals.rs:2953`

---

### FUNCTION: `clock`

**Documentation:**

```
The `Clock` global (`game.dll+0x3326348`), or `None`.
```

**Signature:**

```rust
pub fn clock(&self) -> Option<Clock<'_>>
```

**Location:** `hf_globals.rs:2958`

---

### FUNCTION: `engine_api`

**Documentation:**

```
The `EngineApi` global (`game.dll+0x3326308`), or `None`.
```

**Signature:**

```rust
pub fn engine_api(&self) -> Option<EngineApi<'_>>
```

**Location:** `hf_globals.rs:2963`

---

### FUNCTION: `engine_unit_api`

**Documentation:**

```
The `EngineUnitApi` global (`game.dll+0x3326310`), or `None`.
```

**Signature:**

```rust
pub fn engine_unit_api(&self) -> Option<EngineUnitApi<'_>>
```

**Location:** `hf_globals.rs:2968`

---

### FUNCTION: `wwise_api`

**Documentation:**

```
The `WwiseApi` global (`game.dll+0x3326318`), or `None`.
```

**Signature:**

```rust
pub fn wwise_api(&self) -> Option<WwiseApi<'_>>
```

**Location:** `hf_globals.rs:2976`

---

### FUNCTION: `ability_manager`

**Documentation:**

```
The `AbilityManager` global (`game.dll+0x3326640`), or `None`.
```

**Signature:**

```rust
pub fn ability_manager(&self) -> Option<AbilityManager<'_>>
```

**Location:** `hf_globals.rs:2981`

---

### FUNCTION: `weapon_linker_manager`

**Documentation:**

```
The `WeaponLinkerManager` global (`game.dll+0x33267F8`), or `None`.
```

**Signature:**

```rust
pub fn weapon_linker_manager(&self) -> Option<WeaponLinkerManager<'_>>
```

**Location:** `hf_globals.rs:2989`

---

### FUNCTION: `seeking_missile_manager`

**Documentation:**

```
The `SeekingMissileManager` global (`game.dll+0x3326DF0`), or `None`.
```

**Signature:**

```rust
pub fn seeking_missile_manager(&self) -> Option<SeekingMissileManager<'_>>
```

**Location:** `hf_globals.rs:2997`

---

### FUNCTION: `laser_designator_manager`

**Documentation:**

```
The `LaserDesignatorManager` global (`game.dll+0x3326960`), or `None`.
```

**Signature:**

```rust
pub fn laser_designator_manager(&self) -> Option<LaserDesignatorManager<'_>>
```

**Location:** `hf_globals.rs:3005`

---

### FUNCTION: `guidance_targets`

**Documentation:**

```
The `GuidanceTargets` global (`game.dll+0x3326BD8`), or `None`.
```

**Signature:**

```rust
pub fn guidance_targets(&self) -> Option<GuidanceTargets<'_>>
```

**Location:** `hf_globals.rs:3013`

---

### FUNCTION: `explosive_manager`

**Documentation:**

```
The `ExplosiveManager` global (`game.dll+0x3326728`), or `None`.
```

**Signature:**

```rust
pub fn explosive_manager(&self) -> Option<ExplosiveManager<'_>>
```

**Location:** `hf_globals.rs:3021`

---

### FUNCTION: `equipment_manager`

**Documentation:**

```
The `EquipmentManager` global (`game.dll+0x3326DC0`), or `None`.
```

**Signature:**

```rust
pub fn equipment_manager(&self) -> Option<EquipmentManager<'_>>
```

**Location:** `hf_globals.rs:3029`

---

### FUNCTION: `remote_owners`

**Documentation:**

```
The `RemoteOwners` global, or `None`.
```

**Signature:**

```rust
pub fn remote_owners(&self) -> Option<RemoteOwners<'_>>
```

**Location:** `hf_globals.rs:3037`

---

### FUNCTION: `hellpod_rack_manager`

**Documentation:**

```
The `HellpodRackManager` global (`game.dll+0x3326A58`), or `None`.
```

**Signature:**

```rust
pub fn hellpod_rack_manager(&self) -> Option<HellpodRackManager<'_>>
```

**Location:** `hf_globals.rs:3045`

---

### FUNCTION: `attachable_manager`

**Documentation:**

```
The `AttachableManager` global (`game.dll+0x3326698`), or `None`.
```

**Signature:**

```rust
pub fn attachable_manager(&self) -> Option<AttachableManager<'_>>
```

**Location:** `hf_globals.rs:3053`

---

### FUNCTION: `mount_manager`

**Documentation:**

```
The `MountManager` global (`game.dll+0x3326438`), or `None`.
```

**Signature:**

```rust
pub fn mount_manager(&self) -> Option<MountManager<'_>>
```

**Location:** `hf_globals.rs:3061`

---

### FUNCTION: `drop_anchors`

**Documentation:**

```
The `DropAnchors` global (`game.dll+0x3326658`), or `None`.
```

**Signature:**

```rust
pub fn drop_anchors(&self) -> Option<DropAnchors<'_>>
```

**Location:** `hf_globals.rs:3066`

---

### FUNCTION: `perception_manager`

**Documentation:**

```
The `PerceptionManager` global (`game.dll+0x3326548`), or `None`.
```

**Signature:**

```rust
pub fn perception_manager(&self) -> Option<PerceptionManager<'_>>
```

**Location:** `hf_globals.rs:3071`

---

### FUNCTION: `weapon_manager`

**Documentation:**

```
The `WeaponManager` global (`game.dll+0x3326660`), or `None`.
```

**Signature:**

```rust
pub fn weapon_manager(&self) -> Option<WeaponManager<'_>>
```

**Location:** `hf_globals.rs:3079`

---

### FUNCTION: `magazine_manager`

**Documentation:**

```
The `MagazineManager` global, or `None`.
```

**Signature:**

```rust
pub fn magazine_manager(&self) -> Option<MagazineManager<'_>>
```

**Location:** `hf_globals.rs:3087`

---

### FUNCTION: `weapon_magazines`

**Documentation:**

```
The `WeaponMagazines` global (`game.dll+0x3326648`), or `None`.
```

**Signature:**

```rust
pub fn weapon_magazines(&self) -> Option<WeaponMagazines<'_>>
```

**Location:** `hf_globals.rs:3095`

---

### FUNCTION: `magazine_refills`

**Documentation:**

```
The `MagazineRefills` global, or `None`.
```

**Signature:**

```rust
pub fn magazine_refills(&self) -> Option<MagazineRefills<'_>>
```

**Location:** `hf_globals.rs:3103`

---

### FUNCTION: `weapon_targeting`

**Documentation:**

```
The `WeaponTargeting` global (`game.dll+0x3326D30`), or `None`.
```

**Signature:**

```rust
pub fn weapon_targeting(&self) -> Option<WeaponTargeting<'_>>
```

**Location:** `hf_globals.rs:3111`

---

### FUNCTION: `shield_manager`

**Documentation:**

```
The `ShieldManager` global (`game.dll+0x3326630`), or `None`.
```

**Signature:**

```rust
pub fn shield_manager(&self) -> Option<ShieldManager<'_>>
```

**Location:** `hf_globals.rs:3119`

---

### FUNCTION: `customization_manager`

**Documentation:**

```
The `CustomizationManager` global (`game.dll+0x33264F8`), or `None`.
```

**Signature:**

```rust
pub fn customization_manager(&self) -> Option<CustomizationManager<'_>>
```

**Location:** `hf_globals.rs:3127`

---

### FUNCTION: `kit_list`

**Documentation:**

```
The `KitList` global, or `None`.
```

**Signature:**

```rust
pub fn kit_list(&self) -> Option<KitList<'_>>
```

**Location:** `hf_globals.rs:3135`

---

### FUNCTION: `bombardment_manager`

**Documentation:**

```
The `BombardmentManager` global (`game.dll+0x3326CE8`), or `None`.
```

**Signature:**

```rust
pub fn bombardment_manager(&self) -> Option<BombardmentManager<'_>>
```

**Location:** `hf_globals.rs:3143`

---

### FUNCTION: `progression`

**Documentation:**

```
The `Progression` global (`game.dll+0x347CEF8`), or `None`.
```

**Signature:**

```rust
pub fn progression(&self) -> Option<Progression<'_>>
```

**Location:** `hf_globals.rs:3151`

---

### FUNCTION: `progression_manager`

**Documentation:**

```
The `ProgressionManager` global, or `None`.
```

**Signature:**

```rust
pub fn progression_manager(&self) -> Option<ProgressionManager<'_>>
```

**Location:** `hf_globals.rs:3156`

---

### FUNCTION: `player_history`

**Documentation:**

```
The `PlayerHistory` global (`game.dll+0x347CE50`), or `None`.
```

**Signature:**

```rust
pub fn player_history(&self) -> Option<PlayerHistory<'_>>
```

**Location:** `hf_globals.rs:3164`

---

### FUNCTION: `profile`

**Documentation:**

```
The `Profile` global (`game.dll+0x347CDD8`), or `None`.
```

**Signature:**

```rust
pub fn profile(&self) -> Option<Profile<'_>>
```

**Location:** `hf_globals.rs:3172`

---

### FUNCTION: `menu_states`

**Documentation:**

```
The `MenuStates` global (`game.dll+0x347CE28`), or `None`.
```

**Signature:**

```rust
pub fn menu_states(&self) -> Option<MenuStates<'_>>
```

**Location:** `hf_globals.rs:3177`

---

### FUNCTION: `ui_manager`

**Documentation:**

```
The `UiManager` global, or `None`.
```

**Signature:**

```rust
pub fn ui_manager(&self) -> Option<UiManager<'_>>
```

**Location:** `hf_globals.rs:3182`

---

### FUNCTION: `menu_stack`

**Documentation:**

```
The `MenuStack` global (`game.dll+0x347CE38`), or `None`.
```

**Signature:**

```rust
pub fn menu_stack(&self) -> Option<MenuStack<'_>>
```

**Location:** `hf_globals.rs:3187`

---

### FUNCTION: `armory`

**Documentation:**

```
The `Armory` global (`game.dll+0x33269E8`), or `None`.
```

**Signature:**

```rust
pub fn armory(&self) -> Option<Armory<'_>>
```

**Location:** `hf_globals.rs:3192`

---

### FUNCTION: `thumbnail_manager`

**Documentation:**

```
The `ThumbnailManager` global (`game.dll+0x347CD80`), or `None`.
```

**Signature:**

```rust
pub fn thumbnail_manager(&self) -> Option<ThumbnailManager<'_>>
```

**Location:** `hf_globals.rs:3197`

---

### FUNCTION: `package_system`

**Documentation:**

```
The `PackageSystem` global (`game.dll+0x347CEB0`), or `None`.
```

**Signature:**

```rust
pub fn package_system(&self) -> Option<PackageSystem<'_>>
```

**Location:** `hf_globals.rs:3205`

---

### FUNCTION: `game_config`

**Documentation:**

```
The `GameConfig` global (`game.dll+0x347CDF8`), or `None`.
```

**Signature:**

```rust
pub fn game_config(&self) -> Option<GameConfig<'_>>
```

**Location:** `hf_globals.rs:3213`

---

### FUNCTION: `navigation_system`

**Documentation:**

```
The `NavigationSystem` global (`game.dll+0x33263C8`), or `None`.
```

**Signature:**

```rust
pub fn navigation_system(&self) -> Option<NavigationSystem<'_>>
```

**Location:** `hf_globals.rs:3218`

---

### FUNCTION: `physics_plugin`

**Documentation:**

```
The `PhysicsPlugin` global (`game.dll+0x3326380`), or `None`.
```

**Signature:**

```rust
pub fn physics_plugin(&self) -> Option<PhysicsPlugin<'_>>
```

**Location:** `hf_globals.rs:3226`

---

### FUNCTION: `objective_manager`

**Documentation:**

```
The `ObjectiveManager` global (`game.dll+0x3326DA0`), or `None`.
```

**Signature:**

```rust
pub fn objective_manager(&self) -> Option<ObjectiveManager<'_>>
```

**Location:** `hf_globals.rs:3234`

---

### FUNCTION: `hive_mind_manager`

**Documentation:**

```
The `HiveMindManager` global (`game.dll+0x3326D10`), or `None`.
```

**Signature:**

```rust
pub fn hive_mind_manager(&self) -> Option<HiveMindManager<'_>>
```

**Location:** `hf_globals.rs:3242`

---

### FUNCTION: `mission_timers`

**Documentation:**

```
The `MissionTimers` global, or `None`.
```

**Signature:**

```rust
pub fn mission_timers(&self) -> Option<MissionTimers<'_>>
```

**Location:** `hf_globals.rs:3250`

---

### FUNCTION: `telemetry`

**Documentation:**

```
The `Telemetry` global (`game.dll+0x347CE18`), or `None`.
```

**Signature:**

```rust
pub fn telemetry(&self) -> Option<Telemetry<'_>>
```

**Location:** `hf_globals.rs:3258`

---

### FUNCTION: `guard_forces`

**Documentation:**

```
The `GuardForces` global (`game.dll+0x33265C0`), or `None`.
```

**Signature:**

```rust
pub fn guard_forces(&self) -> Option<GuardForces<'_>>
```

**Location:** `hf_globals.rs:3263`

---

### FUNCTION: `unit_registry`

**Documentation:**

```
The `UnitRegistry` global (`helldivers2.exe+0x1A100F0`), or `None`.
```

**Signature:**

```rust
pub fn unit_registry(&self) -> Option<UnitRegistry<'_>>
```

**Location:** `hf_globals.rs:3268`

---

### FUNCTION: `engine_core`

**Documentation:**

```
The `EngineCore` global (`helldivers2.exe+0x1A10208`), or `None`.
```

**Signature:**

```rust
pub fn engine_core(&self) -> Option<EngineCore<'_>>
```

**Location:** `hf_globals.rs:3273`

---

### FUNCTION: `network_manager`

**Documentation:**

```
The `NetworkManager` global (`helldivers2.exe+0x1A10278`), or `None`.
```

**Signature:**

```rust
pub fn network_manager(&self) -> Option<NetworkManager<'_>>
```

**Location:** `hf_globals.rs:3278`

---

### FUNCTION: `network_config_owner`

**Documentation:**

```
The `NetworkConfigOwner` global (`helldivers2.exe+0x1A10268`), or `None`.
```

**Signature:**

```rust
pub fn network_config_owner(&self) -> Option<NetworkConfigOwner<'_>>
```

**Location:** `hf_globals.rs:3286`

---

### FUNCTION: `engine_entity_index`

**Documentation:**

```
The `EngineEntityIndex` global (`helldivers2.exe+0x1B135B8`), or `None`.
```

**Signature:**

```rust
pub fn engine_entity_index(&self) -> Option<EngineEntityIndex<'_>>
```

**Location:** `hf_globals.rs:3294`

---

### FUNCTION: `nav_worlds`

**Documentation:**

```
The `NavWorlds` global (`helldivers2.exe+0x27C30B8`), or `None`.
```

**Signature:**

```rust
pub fn nav_worlds(&self) -> Option<NavWorlds<'_>>
```

**Location:** `hf_globals.rs:3302`

---

### FUNCTION: `physics_properties`

**Documentation:**

```
The `PhysicsProperties` global (`helldivers2.exe+0x27C5E48`), or `None`.
```

**Signature:**

```rust
pub fn physics_properties(&self) -> Option<PhysicsProperties<'_>>
```

**Location:** `hf_globals.rs:3307`

---

### FUNCTION: `collision_filter_a`

**Documentation:**

```
The `CollisionFilterA` global (`helldivers2.exe+0x27C5E40`), or `None`.
```

**Signature:**

```rust
pub fn collision_filter_a(&self) -> Option<CollisionFilterA<'_>>
```

**Location:** `hf_globals.rs:3315`

---

### FUNCTION: `collision_filter_b`

**Documentation:**

```
The `CollisionFilterB` global (`helldivers2.exe+0x27C5B90`), or `None`.
```

**Signature:**

```rust
pub fn collision_filter_b(&self) -> Option<CollisionFilterB<'_>>
```

**Location:** `hf_globals.rs:3323`

---

### FUNCTION: `status_receivers`

**Documentation:**

```
The `StatusReceivers` global (`game.dll+0x3326620`), or `None`.
```

**Signature:**

```rust
pub fn status_receivers(&self) -> Option<StatusReceivers<'_>>
```

**Location:** `hf_globals.rs:3331`

---

### FUNCTION: `component_world`

**Documentation:**

```
The `ComponentWorld` global (`game.dll+0x346BFC8`), or `None`.
```

**Signature:**

```rust
pub fn component_world(&self) -> Option<ComponentWorld<'_>>
```

**Location:** `hf_globals.rs:3339`

---

### FUNCTION: `game_mode_mission`

**Documentation:**

```
The `GameModeMission` global (`game.dll+0x3326D60`), or `None`.
```

**Signature:**

```rust
pub fn game_mode_mission(&self) -> Option<GameModeMission<'_>>
```

**Location:** `hf_globals.rs:3347`

---

### FUNCTION: `career_stats`

**Documentation:**

```
The `CareerStats` global (`game.dll+0x346D570`), or `None`.
```

**Signature:**

```rust
pub fn career_stats(&self) -> Option<CareerStats<'_>>
```

**Location:** `hf_globals.rs:3355`

---

### FUNCTION: `projectile_weapons`

**Documentation:**

```
The `ProjectileWeapons` global (`game.dll+0x33266D8`), or `None`.
```

**Signature:**

```rust
pub fn projectile_weapons(&self) -> Option<ProjectileWeapons<'_>>
```

**Location:** `hf_globals.rs:3360`

---

### FUNCTION: `weapon_datas`

**Documentation:**

```
The `WeaponDatas` global (`game.dll+0x3326CE0`), or `None`.
```

**Signature:**

```rust
pub fn weapon_datas(&self) -> Option<WeaponDatas<'_>>
```

**Location:** `hf_globals.rs:3368`

---

### FUNCTION: `beam_weapons`

**Documentation:**

```
The `BeamWeapons` global (`game.dll+0x3326A20`), or `None`.
```

**Signature:**

```rust
pub fn beam_weapons(&self) -> Option<BeamWeapons<'_>>
```

**Location:** `hf_globals.rs:3373`

---

### FUNCTION: `linked_ammo`

**Documentation:**

```
The `LinkedAmmo` global (`game.dll+0x3326AA8`), or `None`.
```

**Signature:**

```rust
pub fn linked_ammo(&self) -> Option<LinkedAmmo<'_>>
```

**Location:** `hf_globals.rs:3378`

---

### FUNCTION: `corpses`

**Documentation:**

```
The `Corpses` global (`game.dll+0x3326920`), or `None`.
```

**Signature:**

```rust
pub fn corpses(&self) -> Option<Corpses<'_>>
```

**Location:** `hf_globals.rs:3383`

---

### FUNCTION: `weapon_wind_ups`

**Documentation:**

```
The `WeaponWindUps` global (`game.dll+0x33267A0`), or `None`.
```

**Signature:**

```rust
pub fn weapon_wind_ups(&self) -> Option<WeaponWindUps<'_>>
```

**Location:** `hf_globals.rs:3388`

---

### FUNCTION: `recharges`

**Documentation:**

```
The `Recharges` global (`game.dll+0x3326768`), or `None`.
```

**Signature:**

```rust
pub fn recharges(&self) -> Option<Recharges<'_>>
```

**Location:** `hf_globals.rs:3396`

---

### FUNCTION: `weapon_reloads`

**Documentation:**

```
The `WeaponReloads` global (`game.dll+0x3326A70`), or `None`.
```

**Signature:**

```rust
pub fn weapon_reloads(&self) -> Option<WeaponReloads<'_>>
```

**Location:** `hf_globals.rs:3401`

---

### FUNCTION: `weapon_rounds_manager`

**Documentation:**

```
The `WeaponRoundsManager` global (`game.dll+0x3326CF0`), or `None`.
```

**Signature:**

```rust
pub fn weapon_rounds_manager(&self) -> Option<WeaponRoundsManager<'_>>
```

**Location:** `hf_globals.rs:3409`

---

### FUNCTION: `weapon_charges`

**Documentation:**

```
The `WeaponCharges` global (`game.dll+0x3326C20`), or `None`.
```

**Signature:**

```rust
pub fn weapon_charges(&self) -> Option<WeaponCharges<'_>>
```

**Location:** `hf_globals.rs:3417`

---

### FUNCTION: `throwers`

**Documentation:**

```
The `Throwers` global (`game.dll+0x3326880`), or `None`.
```

**Signature:**

```rust
pub fn throwers(&self) -> Option<Throwers<'_>>
```

**Location:** `hf_globals.rs:3425`

---

### FUNCTION: `throwables`

**Documentation:**

```
The `Throwables` global (`game.dll+0x33264C0`), or `None`.
```

**Signature:**

```rust
pub fn throwables(&self) -> Option<Throwables<'_>>
```

**Location:** `hf_globals.rs:3430`

---

### FUNCTION: `arc_weapons`

**Documentation:**

```
The `ArcWeapons` global (`game.dll+0x3326C10`), or `None`.
```

**Signature:**

```rust
pub fn arc_weapons(&self) -> Option<ArcWeapons<'_>>
```

**Location:** `hf_globals.rs:3435`

---

### FUNCTION: `weapon_heats`

**Documentation:**

```
The `WeaponHeats` global (`game.dll+0x3326D48`), or `None`.
```

**Signature:**

```rust
pub fn weapon_heats(&self) -> Option<WeaponHeats<'_>>
```

**Location:** `hf_globals.rs:3440`

---

### FUNCTION: `ability_weapons`

**Documentation:**

```
The `AbilityWeapons` global (`game.dll+0x3326A10`), or `None`.
```

**Signature:**

```rust
pub fn ability_weapons(&self) -> Option<AbilityWeapons<'_>>
```

**Location:** `hf_globals.rs:3445`

---

### FUNCTION: `melee_weapons`

**Documentation:**

```
The `MeleeWeapons` global (`game.dll+0x3326B78`), or `None`.
```

**Signature:**

```rust
pub fn melee_weapons(&self) -> Option<MeleeWeapons<'_>>
```

**Location:** `hf_globals.rs:3453`

---

### FUNCTION: `weapon_customizations`

**Documentation:**

```
The `WeaponCustomizations` global (`game.dll+0x3326A38`), or `None`.
```

**Signature:**

```rust
pub fn weapon_customizations(&self) -> Option<WeaponCustomizations<'_>>
```

**Location:** `hf_globals.rs:3458`

---

### FUNCTION: `ai_spawner_manager`

**Documentation:**

```
The `AiSpawnerManager` global (`game.dll+0x33265C8`), or `None`.
```

**Signature:**

```rust
pub fn ai_spawner_manager(&self) -> Option<AiSpawnerManager<'_>>
```

**Location:** `hf_globals.rs:3466`

---

### FUNCTION: `bughole_manager`

**Documentation:**

```
The `BugholeManager` global (`game.dll+0x33267B0`), or `None`.
```

**Signature:**

```rust
pub fn bughole_manager(&self) -> Option<BugholeManager<'_>>
```

**Location:** `hf_globals.rs:3474`

---

### FUNCTION: `vehicle_motion_manager`

**Documentation:**

```
The `VehicleMotionManager` global (`game.dll+0x3326458`), or `None`.
```

**Signature:**

```rust
pub fn vehicle_motion_manager(&self) -> Option<VehicleMotionManager<'_>>
```

**Location:** `hf_globals.rs:3482`

---

### FUNCTION: `vehicle_manager`

**Documentation:**

```
The `VehicleManager` global (`game.dll+0x3326668`), or `None`.
```

**Signature:**

```rust
pub fn vehicle_manager(&self) -> Option<VehicleManager<'_>>
```

**Location:** `hf_globals.rs:3490`

---

### FUNCTION: `squad_transport_manager`

**Documentation:**

```
The `SquadTransportManager` global (`game.dll+0x3326CC0`), or `None`.
```

**Signature:**

```rust
pub fn squad_transport_manager(&self) -> Option<SquadTransportManager<'_>>
```

**Location:** `hf_globals.rs:3498`

---

### FUNCTION: `squad_formation_manager`

**Documentation:**

```
The `SquadFormationManager` global (`game.dll+0x3326A88`), or `None`.
```

**Signature:**

```rust
pub fn squad_formation_manager(&self) -> Option<SquadFormationManager<'_>>
```

**Location:** `hf_globals.rs:3506`

---

### FUNCTION: `gore_manager`

**Documentation:**

```
The `GoreManager` global (`game.dll+0x33264D0`), or `None`.
```

**Signature:**

```rust
pub fn gore_manager(&self) -> Option<GoreManager<'_>>
```

**Location:** `hf_globals.rs:3514`

---

### FUNCTION: `stratagem_blocker_manager`

**Documentation:**

```
The `StratagemBlockerManager` global (`game.dll+0x3326568`), or `None`.
```

**Signature:**

```rust
pub fn stratagem_blocker_manager(&self) -> Option<StratagemBlockerManager<'_>>
```

**Location:** `hf_globals.rs:3519`

---

### FUNCTION: `orbital_ability_manager`

**Documentation:**

```
The `OrbitalAbilityManager` global (`game.dll+0x33267F0`), or `None`.
```

**Signature:**

```rust
pub fn orbital_ability_manager(&self) -> Option<OrbitalAbilityManager<'_>>
```

**Location:** `hf_globals.rs:3527`

---

### FUNCTION: `hellpod_payload_manager`

**Documentation:**

```
The `HellpodPayloadManager` global (`game.dll+0x3326560`), or `None`.
```

**Signature:**

```rust
pub fn hellpod_payload_manager(&self) -> Option<HellpodPayloadManager<'_>>
```

**Location:** `hf_globals.rs:3535`

---

### FUNCTION: `unit_manager`

**Documentation:**

```
The `UnitManager` global (`game.dll+0x3326508`), or `None`.
```

**Signature:**

```rust
pub fn unit_manager(&self) -> Option<UnitManager<'_>>
```

**Location:** `hf_globals.rs:3543`

---

### FUNCTION: `rotation_manager`

**Documentation:**

```
The `RotationManager` global (`game.dll+0x33264A0`), or `None`.
```

**Signature:**

```rust
pub fn rotation_manager(&self) -> Option<RotationManager<'_>>
```

**Location:** `hf_globals.rs:3548`

---

### FUNCTION: `displacement_manager`

**Documentation:**

```
The `DisplacementManager` global (`game.dll+0x3326AC8`), or `None`.
```

**Signature:**

```rust
pub fn displacement_manager(&self) -> Option<DisplacementManager<'_>>
```

**Location:** `hf_globals.rs:3556`

---

### FUNCTION: `jumppack_manager`

**Documentation:**

```
The `JumppackManager` global (`game.dll+0x3326BB8`), or `None`.
```

**Signature:**

```rust
pub fn jumppack_manager(&self) -> Option<JumppackManager<'_>>
```

**Location:** `hf_globals.rs:3564`

---

### FUNCTION: `eagle_manager`

**Documentation:**

```
The `EagleManager` global (`game.dll+0x3326650`), or `None`.
```

**Signature:**

```rust
pub fn eagle_manager(&self) -> Option<EagleManager<'_>>
```

**Location:** `hf_globals.rs:3572`

---

### FUNCTION: `encounter_manager`

**Documentation:**

```
The `EncounterManager` global (`game.dll+0x3326618`), or `None`.
```

**Signature:**

```rust
pub fn encounter_manager(&self) -> Option<EncounterManager<'_>>
```

**Location:** `hf_globals.rs:3577`

---

### FUNCTION: `ai_squad_manager`

**Documentation:**

```
The `AiSquadManager` global (`game.dll+0x33265A0`), or `None`.
```

**Signature:**

```rust
pub fn ai_squad_manager(&self) -> Option<AiSquadManager<'_>>
```

**Location:** `hf_globals.rs:3585`

---

### FUNCTION: `sensor_eye_manager`

**Documentation:**

```
The `SensorEyeManager` global (`game.dll+0x3326520`), or `None`.
```

**Signature:**

```rust
pub fn sensor_eye_manager(&self) -> Option<SensorEyeManager<'_>>
```

**Location:** `hf_globals.rs:3593`

---

### FUNCTION: `turret_manager`

**Documentation:**

```
The `TurretManager` global (`game.dll+0x3326D70`), or `None`.
```

**Signature:**

```rust
pub fn turret_manager(&self) -> Option<TurretManager<'_>>
```

**Location:** `hf_globals.rs:3601`

---

### FUNCTION: `locomotion_manager`

**Documentation:**

```
The `LocomotionManager` global (`game.dll+0x3326CF8`), or `None`.
```

**Signature:**

```rust
pub fn locomotion_manager(&self) -> Option<LocomotionManager<'_>>
```

**Location:** `hf_globals.rs:3609`

---

## File: `hf_net.rs`

### STRUCT: `MessageEvent`

**Documentation:**

```
A message from the same mod on another machine of the lobby.

It arrives through [`HellForgeApi::on_message`]; `data` is valid during the
callback only.
```

**Signature:**

```rust
pub struct MessageEvent<'a>
```

**Location:** `hf_net.rs:47`

---

### STRUCT: `ShareEvent`

**Documentation:**

```
One row of this mod's shared table, as it arrived, changed or went away.

It arrives through [`HellForgeApi::on_share`]; `value` is valid during the
callback only.
```

**Signature:**

```rust
pub struct ShareEvent<'a>
```

**Location:** `hf_net.rs:59`

---

### STRUCT: `RpcEvent`

**Documentation:**

```
One RPC this machine received (`HfRpcEvent`).

It is valid during the listener's call only; [`rpc_listen`](HellForgeApi::rpc_listen)
passes a reference to it. Read its arguments with [`reader`](Self::reader),
or decode a named RPC with [`RpcMessage::decode`].
```

**Signature:**

```rust
pub struct RpcEvent<'a>
```

**Location:** `hf_net.rs:257`

---

### FUNCTION: `sender`

**Documentation:**

```
The peer that sent it.
```

**Signature:**

```rust
pub const fn sender(&self) -> u64
```

**Location:** `hf_net.rs:265`

---

### FUNCTION: `rpc`

**Documentation:**

```
Its id (`HF_RPC_...`, or [`rpc::ALL`] in `rpc_listen`).
```

**Signature:**

```rust
pub const fn rpc(&self) -> u32
```

**Location:** `hf_net.rs:270`

---

### FUNCTION: `count`

**Documentation:**

```
How many argument entries it has, including each array's count entry.
```

**Signature:**

```rust
pub const fn count(&self) -> usize
```

**Location:** `hf_net.rs:275`

---

### FUNCTION: `args`

**Documentation:**

```
The raw arguments, for callers that walk them themselves.
```

**Signature:**

```rust
pub const fn args(&self) -> &'a [HfRpcArg]
```

**Location:** `hf_net.rs:280`

---

### FUNCTION: `reader`

**Documentation:**

```
A cursor over its arguments.
```

**Signature:**

```rust
pub fn reader(&self) -> RpcReader<'a>
```

**Location:** `hf_net.rs:285`

---

### STRUCT: `RpcReader`

**Documentation:**

```
Reads the arguments of an [`RpcEvent`] in their declared order.

Each method returns `None` when the next argument is missing, has another
kind, or its value does not fit. [`finish`](Self::finish) checks that no
argument is left over.
```

**Signature:**

```rust
pub struct RpcReader<'a>
```

**Location:** `hf_net.rs:314`

---

### FUNCTION: `bool`

**Documentation:**

```
The next argument as a `bool`.
```

**Signature:**

```rust
pub fn bool(&mut self) -> Option<bool>
```

**Location:** `hf_net.rs:340`

---

### FUNCTION: `int`

**Documentation:**

```
The next argument as an `int`.
```

**Signature:**

```rust
pub fn int(&mut self) -> Option<i32>
```

**Location:** `hf_net.rs:345`

---

### FUNCTION: `float`

**Documentation:**

```
The next argument as a `float`.
```

**Signature:**

```rust
pub fn float(&mut self) -> Option<f32>
```

**Location:** `hf_net.rs:350`

---

### FUNCTION: `vector3`

**Documentation:**

```
The next argument as a `vector3`.
```

**Signature:**

```rust
pub fn vector3(&mut self) -> Option<[f32
```

**Location:** `hf_net.rs:355`

---

### FUNCTION: `quaternion`

**Documentation:**

```
The next argument as a `quaternion`.
```

**Signature:**

```rust
pub fn quaternion(&mut self) -> Option<[f32
```

**Location:** `hf_net.rs:360`

---

### FUNCTION: `string`

**Documentation:**

```
The next argument as a string. The bytes are copied, so the result
outlives the event.
```

**Signature:**

```rust
pub fn string(&mut self) -> Option<String>
```

**Location:** `hf_net.rs:366`

---

### FUNCTION: `u32`

**Documentation:**

```
The next argument as a `u32`.
```

**Signature:**

```rust
pub fn u32(&mut self) -> Option<u32>
```

**Location:** `hf_net.rs:378`

---

### FUNCTION: `id64`

**Documentation:**

```
The next argument as an `id64` (a name hash).
```

**Signature:**

```rust
pub fn id64(&mut self) -> Option<u64>
```

**Location:** `hf_net.rs:383`

---

### FUNCTION: `u64`

**Documentation:**

```
The next argument as a `u64`.
```

**Signature:**

```rust
pub fn u64(&mut self) -> Option<u64>
```

**Location:** `hf_net.rs:388`

---

### FUNCTION: `direction`

**Documentation:**

```
The next argument as a `direction`.
```

**Signature:**

```rust
pub fn direction(&mut self) -> Option<[f32
```

**Location:** `hf_net.rs:393`

---

### FUNCTION: `vector2`

**Documentation:**

```
The next argument as a `vector2`.
```

**Signature:**

```rust
pub fn vector2(&mut self) -> Option<[f32
```

**Location:** `hf_net.rs:398`

---

### FUNCTION: `array`

**Documentation:**

```
The next argument as an array of at most `max` values, read by `read`.
```

**Signature:**

```rust
pub fn array<T>( &mut self, max: usize, mut read: impl FnMut(&mut Self) -> Option<T>, ) -> Option<Vec<T>>
```

**Location:** `hf_net.rs:403`

---

### FUNCTION: `finish`

**Documentation:**

```
Whether every argument was read.
```

**Signature:**

```rust
pub fn finish(&self) -> bool
```

**Location:** `hf_net.rs:423`

---

### FUNCTION: `send`

**Documentation:**

```
Sends a message to the same mod on other machines of the lobby.

`to` is [`TO_ALL`], [`TO_HOST`], or a peer id from a
[`MessageEvent::from`]. At most [`MESSAGE_MAX`] bytes. Returns `true`
when the message was queued.
```

**Signature:**

```rust
pub fn send(&self, to: u64, data: &[u8]) -> bool
```

**Location:** `hf_net.rs:557`

---

### FUNCTION: `share_set`

**Documentation:**

```
Sets a row of this mod's shared table (host only).

An empty `value` removes the row. Returns `true` when set.
```

**Signature:**

```rust
pub fn share_set(&self, key: u64, value: &[u8]) -> bool
```

**Location:** `hf_net.rs:575`

---

### FUNCTION: `share_get`

**Documentation:**

```
One row of this mod's shared table on this machine.

Returns `None` when the row is absent.
```

**Signature:**

```rust
pub fn share_get(&self, key: u64) -> Option<Vec<u8>>
```

**Location:** `hf_net.rs:600`

---

### FUNCTION: `share_row`

**Documentation:**

```
The `index`-th row of this mod's shared table on this machine.

Returns the key and value, or `None` past the last row.
```

**Signature:**

```rust
pub fn share_row(&self, index: u32) -> Option<(u64, Vec<u8>)>
```

**Location:** `hf_net.rs:622`

---

### FUNCTION: `on_message`

**Documentation:**

```
Calls `callback` when the same mod on another machine sends a message
(`HF_ON_MESSAGE`).

The callback runs on the game thread, so it must be `Send`. It stays
registered for the session (the API has no unregister call).
Returns `true` when the listener was registered.
```

**Signature:**

```rust
pub fn on_message<F>(&self, callback: F) -> bool where F: FnMut(&HellForgeApi, MessageEvent<'_>) + Send + 'static,
```

**Location:** `hf_net.rs:654`

---

### FUNCTION: `on_share`

**Documentation:**

```
Calls `callback` when a row of this mod's shared table arrives, changes
or goes (`HF_ON_SHARE`).

The callback runs on the game thread, so it must be `Send`. It stays
registered for the session (the API has no unregister call).
Returns `true` when the listener was registered.
```

**Signature:**

```rust
pub fn on_share<F>(&self, callback: F) -> bool where F: FnMut(&HellForgeApi, ShareEvent<'_>) + Send + 'static,
```

**Location:** `hf_net.rs:682`

---

### FUNCTION: `rpc_listen`

**Documentation:**

```
Listens to one of the game's RPCs as this machine receives it.

`rpc` is its `HF_RPC_...` id (see [`rpc`]), or [`rpc::ALL`] for every
one. Listeners run on the game thread before the game's own receiver,
highest priority first (equal priorities in the order they listened).
Call it from `#[hf_entry]`.

Returns `true` when listening; `false` when refused (an RPC this build
does not have, or a loader older than SDK 17).
```

**Signature:**

```rust
pub fn rpc_listen<F>(&self, rpc: u32, priority: i32, callback: F) -> bool where F: FnMut(&HellForgeApi, &RpcEvent<'_>) -> RpcAction + Send + 'static,
```

**Location:** `hf_net.rs:711`

---

### FUNCTION: `rpc_send`

**Documentation:**

```
Sends one of the game's RPCs.

`to` is [`TO_ALL`], [`TO_HOST`], or a peer from an
[`RpcEvent::sender`]. The game encodes each argument by its declared
type, so values outside a type's range are clamped or wrap. Call it on
the game thread. Returns `true` when sent.
```

**Signature:**

```rust
pub fn rpc_send(&self, rpc: u32, to: u64, args: &[RpcArg<'_>]) -> bool
```

**Location:** `hf_net.rs:750`

---

### FUNCTION: `rpc_send_message`

**Documentation:**

```
Sends one of the game's RPCs from its typed message
([`RpcMessage`]).

Returns `true` when sent; `false` when refused or when the message has
an array longer than its RPC allows.
```

**Signature:**

```rust
pub fn rpc_send_message<M: RpcMessage>(&self, to: u64, message: &M) -> bool
```

**Location:** `hf_net.rs:789`

---

### FUNCTION: `rpc_listen_message`

**Documentation:**

```
Listens to one of the game's RPCs and decodes it into its typed message
([`RpcMessage`]).

Like [`rpc_listen`](Self::rpc_listen), but the callback receives the
decoded message instead of the raw event. A message whose arguments do
not decode is logged and left for the game's own receiver.

Returns `true` when listening; `false` when refused.
```

**Signature:**

```rust
pub fn rpc_listen_message<M, F>(&self, priority: i32, callback: F) -> bool where M: RpcMessage + 'static, F: FnMut(&HellForgeApi, M) + Send + 'static,
```

**Location:** `hf_net.rs:804`

---

## File: `hf_overlay.rs`

### STRUCT: `Point`

**Documentation:**

```
A point in screen units.
```

**Signature:**

```rust
pub struct Point
```

**Location:** `hf_overlay.rs:23`

---

### FUNCTION: `new`

**Documentation:**

```
A point at `x`, `y`.
```

**Signature:**

```rust
pub const fn new(x: f32, y: f32) -> Self
```

**Location:** `hf_overlay.rs:32`

---

### STRUCT: `Rect`

**Documentation:**

```
A rectangle in screen units, from `(x0, y0)` to `(x1, y1)`.
```

**Signature:**

```rust
pub struct Rect
```

**Location:** `hf_overlay.rs:40`

---

### FUNCTION: `new`

**Documentation:**

```
A rectangle with the given edges.
```

**Signature:**

```rust
pub const fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self
```

**Location:** `hf_overlay.rs:53`

---

### STRUCT: `Color`

**Documentation:**

```
A colour as the C SDK's `HfColour`: `HF_RGBA(r, g, b, a)`.
```

**Signature:**

```rust
pub struct Color
```

**Location:** `hf_overlay.rs:60`

---

### FUNCTION: `rgb`

**Documentation:**

```
An opaque colour.
```

**Signature:**

```rust
pub const fn rgb(r: u8, g: u8, b: u8) -> Self
```

**Location:** `hf_overlay.rs:72`

---

### FUNCTION: `rgba`

**Documentation:**

```
A colour with an alpha channel.
```

**Signature:**

```rust
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self
```

**Location:** `hf_overlay.rs:77`

---

### FUNCTION: `as_raw`

**Documentation:**

```
The raw `HF_FACE_*` value.
```

**Signature:**

```rust
pub const fn as_raw(self) -> u32
```

**Location:** `hf_overlay.rs:113`

---

### FUNCTION: `as_raw`

**Documentation:**

```
The raw `HF_ALIGN_*` value.
```

**Signature:**

```rust
pub const fn as_raw(self) -> u32
```

**Location:** `hf_overlay.rs:131`

---

### STRUCT: `InputState`

**Documentation:**

```
The mouse and keys for one frame, as the draw callback sees them.
```

**Signature:**

```rust
pub struct InputState
```

**Location:** `hf_overlay.rs:142`

---

### STRUCT: `DrawingContext`

**Documentation:**

```
Drawing for one frame, from the host's `HfDraw`.

Only valid inside a screen's draw callback: the trampoline is the only thing
that constructs it, and it does not outlive the callback's borrow.
```

**Signature:**

```rust
pub struct DrawingContext
```

**Location:** `hf_overlay.rs:241`

---

### FUNCTION: `width`

**Documentation:**

```
The screen's width in units (1080 units high, width units wide).
```

**Signature:**

```rust
pub fn width(&self) -> f32
```

**Location:** `hf_overlay.rs:281`

---

### FUNCTION: `height`

**Documentation:**

```
The screen's height in units (always 1080).
```

**Signature:**

```rust
pub fn height(&self) -> f32
```

**Location:** `hf_overlay.rs:286`

---

### FUNCTION: `pixels`

**Documentation:**

```
Pixels per unit (the window's height / 1080).
```

**Signature:**

```rust
pub fn pixels(&self) -> f32
```

**Location:** `hf_overlay.rs:292`

---

### FUNCTION: `rect`

**Documentation:**

```
A rectangle, filled and optionally outlined.
```

**Signature:**

```rust
pub fn rect(&self, rect: Rect, fill: Color, outline: Option<Color>, thickness: f32)
```

**Location:** `hf_overlay.rs:298`

---

### FUNCTION: `lines`

**Documentation:**

```
An open (`closed = false`) or closed line through `points`.
```

**Signature:**

```rust
pub fn lines(&self, points: &[Point], colour: Color, thickness: f32, closed: bool)
```

**Location:** `hf_overlay.rs:319`

---

### FUNCTION: `polygon`

**Documentation:**

```
A filled polygon; the host triangulates concave ones.
```

**Signature:**

```rust
pub fn polygon(&self, points: &[Point], fill: Color)
```

**Location:** `hf_overlay.rs:337`

---

### FUNCTION: `circle`

**Documentation:**

```
A circle, filled and optionally outlined.
```

**Signature:**

```rust
pub fn circle( &self, centre: Point, radius: f32, fill: Color, outline: Option<Color>, thickness: f32, )
```

**Location:** `hf_overlay.rs:348`

---

### FUNCTION: `text`

**Documentation:**

```
One line of UTF-8 text with its cap height centred on `at.y`.

Returns its width in units, or 0 when the text contains an interior NUL
byte or the host is too old for the call.
```

**Signature:**

```rust
pub fn text( &self, at: Point, text: &str, size: f32, face: Face, align: Align, colour: Color, ) -> f32
```

**Location:** `hf_overlay.rs:369`

---

### FUNCTION: `text_width`

**Documentation:**

```
The width [`DrawingContext::text`] would use.
```

**Signature:**

```rust
pub fn text_width(&self, text: &str, size: f32, face: Face) -> f32
```

**Location:** `hf_overlay.rs:400`

---

### FUNCTION: `image_create`

**Documentation:**

```
Makes a picture from `width * height` RGBA8 pixels, row-major from the
top, or `None` when the host cannot make it or `rgba` is too short.

The picture lives until the returned [`Image`] is dropped.
```

**Signature:**

```rust
pub fn image_create(&self, width: u32, height: u32, rgba: &[u8]) -> Option<Image>
```

**Location:** `hf_overlay.rs:418`

---

### FUNCTION: `image`

**Documentation:**

```
Draws a picture into `box_`, bilinear, multiplied by `tint`.

`part` is the piece to draw, in 0..1 of its width and height; `None` is
all of it.
```

**Signature:**

```rust
pub fn image(&self, image: &Image, box_: Rect, part: Option<Rect>, tint: Color)
```

**Location:** `hf_overlay.rs:444`

---

### FUNCTION: `clip_push`

**Documentation:**

```
Cuts drawing off outside `rect` until [`DrawingContext::clip_pop`].
```

**Signature:**

```rust
pub fn clip_push(&self, rect: Rect)
```

**Location:** `hf_overlay.rs:456`

---

### FUNCTION: `clip_pop`

**Documentation:**

```
Ends the innermost [`DrawingContext::clip_push`].
```

**Signature:**

```rust
pub fn clip_pop(&self)
```

**Location:** `hf_overlay.rs:467`

---

### FUNCTION: `backdrop`

**Documentation:**

```
The game's frame as it was when the screen opened: dimmed (`0` none ..
`1` black), desaturated (`0` .. `1`) and blurred (`radius` in units).
```

**Signature:**

```rust
pub fn backdrop(&self, dim: f32, desaturate: f32, blur: f32)
```

**Location:** `hf_overlay.rs:479`

---

### FUNCTION: `hide_pointer`

**Documentation:**

```
Hides the mouse pointer while a modal screen draws its own cursor.

Call it every frame the cursor is over the screen's own cursor. Older
hosts end at `backdrop`, so this does nothing there.
```

**Signature:**

```rust
pub fn hide_pointer(&self)
```

**Location:** `hf_overlay.rs:494`

---

### STRUCT: `Image`

**Documentation:**

```
A picture made by [`DrawingContext::image_create`].

Drop it inside the draw callback (on the host's render thread): it frees the
host's picture. It is not `Send`, so it cannot move to another thread.
```

**Signature:**

```rust
pub struct Image
```

**Location:** `hf_overlay.rs:525`

---

### FUNCTION: `update`

**Documentation:**

```
Replaces all its pixels, or does nothing when `rgba` is too short.
```

**Signature:**

```rust
pub fn update(&mut self, rgba: &[u8])
```

**Location:** `hf_overlay.rs:535`

---

### STRUCT: `NoOpened`

**Documentation:**

```
The default [`ScreenOpened`]: does nothing.
```

**Signature:**

```rust
pub struct NoOpened
```

**Location:** `hf_overlay.rs:609`

---

### STRUCT: `NoCanOpen`

**Documentation:**

```
The default [`ScreenCanOpen`]: always allows.
```

**Signature:**

```rust
pub struct NoCanOpen
```

**Location:** `hf_overlay.rs:617`

---

### STRUCT: `ScreenSpec`

**Documentation:**

```
A screen to add: its name, key, flags and callbacks.
```

**Signature:**

```rust
pub struct ScreenSpec<D, O, C>
```

**Location:** `hf_overlay.rs:626`

---

### FUNCTION: `new`

**Documentation:**

```
A screen with no `opened` or `can_open` callback.

`key` is the virtual key that opens and closes it (`'M' as u32`), or 0
for none (open it with [`HellForgeApi::screen_show`]).
```

**Signature:**

```rust
pub fn new(name: impl Into<String>, key: u32, modal: bool, draw: D) -> Self
```

**Location:** `hf_overlay.rs:643`

---

### FUNCTION: `on_opened`

**Documentation:**

```
Called when the screen opens and after it closes.
```

**Signature:**

```rust
pub fn on_opened<F>(self, opened: F) -> ScreenSpec<D, F, C> where F: ScreenOpened,
```

**Location:** `hf_overlay.rs:657`

---

### FUNCTION: `on_can_open`

**Documentation:**

```
Called when its key is pressed, to decide whether it may open.
```

**Signature:**

```rust
pub fn on_can_open<F>(self, can_open: F) -> ScreenSpec<D, O, F> where F: ScreenCanOpen,
```

**Location:** `hf_overlay.rs:672`

---

### FUNCTION: `screen_add`

**Documentation:**

```
Adds a screen drawn over the game.

`key` is the virtual key that opens and closes it (`'M' as u32`), or 0
for none (open it with [`HellForgeApi::screen_show`]).

Returns the screen's id (1 and up), or `None` when the loader is older
than SDK 17, the name has an interior NUL byte, or the loader refuses it
(a key another screen already uses, say; the mod's log says why).
```

**Signature:**

```rust
pub fn screen_add<D, O, C>(&self, screen: ScreenSpec<D, O, C>) -> Option<i32> where D: ScreenDraw + 'static, O: ScreenOpened + 'static, C: ScreenCanOpen + 'static,
```

**Location:** `hf_overlay.rs:799`

---

### FUNCTION: `screen_show`

**Documentation:**

```
Opens (`true`) or closes (`false`) one of the mod's screens.

A close sets `input.closing`; draw is called until it returns `false`.
Returns `true` when queued, `false` when the loader is older than SDK 17.
```

**Signature:**

```rust
pub fn screen_show(&self, screen: i32, open: bool) -> bool
```

**Location:** `hf_overlay.rs:848`

---

## File: `hf_ui.rs`

### FUNCTION: `as_raw`

**Documentation:**

```
The raw `HF_UI_*` value.
```

**Signature:**

```rust
pub const fn as_raw(self) -> u32
```

**Location:** `hf_ui.rs:34`

---

### FUNCTION: `screen`

**Documentation:**

```
The screen the event came from.
```

**Signature:**

```rust
pub const fn screen(self) -> i32
```

**Location:** `hf_ui.rs:53`

---

### FUNCTION: `ui_open`

**Documentation:**

```
Opens a screen.

`xaml` is a file of the mod's folder (`"ui/shop.xaml"`) or XAML text.
The screen shows at the next game update; at most 64 mods' screens exist
across all mods.

Returns the screen's id, or `None` when refused (the mod's log says
why).
```

**Signature:**

```rust
pub fn ui_open(&self, xaml: &str, kind: ScreenKind) -> Option<i32>
```

**Location:** `hf_ui.rs:117`

---

### FUNCTION: `ui_set`

**Documentation:**

```
Sets a property of a named element of `screen` from text, as XAML
would.

`element` `None` (or empty) sets the screen's root. For example:
`"Text", "SUPPLY"`; `"Visibility", "Collapsed"`; `"Foreground",
"#FFE900"`.

Returns `true` when queued, `false` when refused or when a string
contains an interior NUL byte.
```

**Signature:**

```rust
pub fn ui_set(&self, screen: i32, element: Option<&str>, property: &str, value: &str) -> bool
```

**Location:** `hf_ui.rs:139`

---

### FUNCTION: `ui_on`

**Documentation:**

```
Calls `callback` when `element` of `screen` is clicked.

With `element` `None` (or empty), calls it when the screen closes
([`HellForgeApi::ui_close`], or Back on a menu), as
[`ScreenEvent::Closed`].

The callback runs on the game thread, so it must be `Send`: `ui_on`
may be called from any thread. The loader keeps it for the session
(the API has no unregister call), so it is not reclaimed until the DLL
is unloaded. Returns `true` when queued, `false` when refused.
```

**Signature:**

```rust
pub fn ui_on<F>(&self, screen: i32, element: Option<&str>, callback: F) -> bool where F: FnMut(&HellForgeApi, ScreenEvent<'_>) + Send + 'static,
```

**Location:** `hf_ui.rs:186`

---

### FUNCTION: `ui_close`

**Documentation:**

```
Closes one of the mod's screens.

A menu closes as the game closes its own. Returns `true` when queued,
`false` when refused.
```

**Signature:**

```rust
pub fn ui_close(&self, screen: i32) -> bool
```

**Location:** `hf_ui.rs:234`

---
