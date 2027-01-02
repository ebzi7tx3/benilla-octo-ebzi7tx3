//! The modern-era globals and small `C_*` namespaces Grid2 (Classic Era shape) walks at load:
//! the unit/roster getters AceDB and the roster modules capture at file scope, the heal-prediction
//! family (which reads data 1.12's protocol does not carry — every one answers its "nothing" value,
//! the same honest-nil rule the rest of this layer follows), the unit-watch registry, and the
//! curve/secret/specialization namespaces Grid2 indexes unguarded.
//!
//! Everything here forwards to a stock global where one exists (`chat_info.rs`'s rule: one
//! implementation owns the answer), and answers a constant where the mechanism does not exist on
//! 1.12 — a tapped-unless-ours predicate over `UnitIsTapped`, an always-calm phase reason, heals
//! and absorbs of zero. Each carries the modern-era shape Grid2 calls, not the retail shape's
//! extra returns: Grid2's era build reads `GetLootMethod()`'s three values, not the master's name.
//!
//! The unit-watch registry mirrors what `SecureStateDriver`-style watching is *for* here: a frame
//! that Grid2 (or any unit-frame addon) asks the client to show and hide with its unit's
//! existence. The reference drives `Show`/`Hide` itself off the attribute; Grid2's era header
//! already does that walk in Lua (`GridGroupHeaders.lua`'s `DisplayButtons`), so the registry
//! stores the registration honestly and drives nothing — the addon keeps the behaviour it tested.

use mlua::{Function, Lua, MultiValue, Table, Value};

use crate::script::Model;

/// Call a stock global with the caller's own arguments (`chat_info.rs`'s helper, kept local so
/// the two files stay independent).
fn stock(lua: &Lua, name: &str, args: MultiValue) -> mlua::Result<MultiValue> {
    let f: Function = lua.globals().get(name)?;
    f.call(args)
}

/// First value of a stock global called with `args`, as a bool.
fn stock_bool(lua: &Lua, name: &str, args: MultiValue) -> mlua::Result<bool> {
    Ok(stock(lua, name, args)?
        .into_iter()
        .next()
        .map(|v| matches!(v, Value::Boolean(true)))
        .unwrap_or(false))
}

/// First value of a stock global called with `args`, as an i64 (nil or non-number answers 0).
fn stock_int(lua: &Lua, name: &str, args: MultiValue) -> mlua::Result<i64> {
    Ok(stock(lua, name, args)?
        .into_iter()
        .next()
        .and_then(|v| match v {
            Value::Integer(i) => Some(i),
            Value::Number(n) if n.is_finite() => Some(n as i64),
            _ => None,
        })
        .unwrap_or(0))
}

/// First value of a stock global called with `args`, as an f64 (nil answers 0.0).
fn stock_num(lua: &Lua, name: &str, args: MultiValue) -> mlua::Result<f64> {
    Ok(stock(lua, name, args)?
        .into_iter()
        .next()
        .and_then(|v| match v {
            Value::Integer(i) => Some(i as f64),
            Value::Number(n) => Some(n),
            _ => None,
        })
        .unwrap_or(0.0))
}

/// Unit token from the first argument, raising the way stock unit getters do on a missing token.
fn unit_arg(lua: &Lua, args: &MultiValue) -> mlua::Result<String> {
    let first = args.iter().next().cloned().unwrap_or(Value::Nil);
    crate::script::binding_abi::string_arg(lua, first, "Usage: UnitX(\"unit\")")
}

/// The last-argument curve of a percent getter: `CurveConstants.ScaleTo100` turns a 0..1
/// fraction into its 0..100 percent, and it is the only curve any caller of these getters
/// passes; a nil or absent curve leaves the fraction as the modern base answer.
fn scale_curve(curve: Option<Value>, fraction: f64) -> Value {
    match curve {
        Some(v @ Value::Table(_)) if is_scale_to_100(&v) => Value::Number(fraction * 100.0),
        _ => Value::Number(fraction),
    }
}

/// `CurveConstants.ScaleTo100` is an opaque built-in curve, so identity is the test: the same
/// table the constant names, not any look-alike.
fn is_scale_to_100(v: &Value) -> bool {
    SCALE_TO_100.with(|c| {
        c.borrow()
            .as_ref()
            .is_some_and(|t| matches!(v, Value::Table(tv) if tv == t))
    })
}

thread_local! {
    /// The one `CurveConstants.ScaleTo100` table, cloned at install for the identity test.
    static SCALE_TO_100: std::cell::RefCell<Option<Table>> =
        const { std::cell::RefCell::new(None) };
}

pub(super) fn install(lua: &Lua) -> mlua::Result<()> {
    let g = lua.globals();

    // ---- the modern GetBuildInfo shape --------------------------------------

    // Stock 1.12's in-game `GetBuildInfo` pushes three strings and never a fourth
    // (`client.rs`, `0x4884a0`). The modern client adds the interface number as the fourth
    // value, and every era-shaped addon reads it — Grid2's headers derive their whole
    // vanilla/tbc/era branching from `select(4, GetBuildInfo())`
    // (`GridGroupHeaders.lua:5`), and a nil there stops the load cold. So the compat layer
    // extends the stock answer with the interface this client implements: 11200, the same
    // number the shipped-UI TOCs carry. Branching keyed on it lands in the vanilla branch
    // (`11200 < 30000`), which is what an era addon running on a 1.12 protocol should take;
    // callers reading the first three strings see no change.
    let stock_build: Function = g.get("GetBuildInfo")?;
    g.set(
        "GetBuildInfo",
        lua.create_function(move |_lua, ()| {
            let mut base = stock_build.call::<MultiValue>(())?;
            if base.len() < 4 {
                base.push_back(Value::Integer(11200));
            }
            Ok(base)
        })?,
    )?;

    // `CLASS_ICON_TCOORDS` is FrameXML data in the era client (the class-icon atlas coords
    // inside the 256x256 `UI-CHARACTERCREATE-CLASSES` texture), which our stock 1.12 FrameXML
    // does not carry. Addons read it to render class icons (Grid2's class portraits and
    // options dropdowns); the nine era classes are the honest set — no data exists for classes
    // the client has no data for.
    let class_icons = lua.create_table()?;
    for (class, (l, r, t, b)) in [
        ("WARRIOR", (0.0, 0.25, 0.03125, 0.25)),
        ("PALADIN", (0.0, 0.25, 0.28125, 0.5)),
        ("HUNTER", (0.25, 0.5, 0.03125, 0.25)),
        ("ROGUE", (0.25, 0.5, 0.28125, 0.5)),
        ("PRIEST", (0.5, 0.75, 0.03125, 0.25)),
        ("SHAMAN", (0.75, 1.0, 0.03125, 0.25)),
        ("MAGE", (0.75, 1.0, 0.28125, 0.5)),
        ("WARLOCK", (0.0, 0.25, 0.53125, 0.75)),
        ("DRUID", (0.75, 1.0, 0.53125, 0.75)),
    ] {
        let coord = lua.create_table()?;
        coord.set(1, l)?;
        coord.set(2, r)?;
        coord.set(3, t)?;
        coord.set(4, b)?;
        class_icons.set(class, coord)?;
    }
    g.set("CLASS_ICON_TCOORDS", class_icons)?;

    // FrameXML texture-path constants the era GlueXML/FrameXML defines but our stock 1.12
    // FrameXML does not. The paths are era-real files: the ready-check X is the standard
    // RaidFrame art, and the plus glyph is the standard button art the era client ships.
    g.set(
        "READY_CHECK_NOT_READY_TEXTURE",
        "Interface\\RaidFrame\\ReadyCheck-NotReady",
    )?;
    g.set(
        "READY_CHECK_READY_TEXTURE",
        "Interface\\RaidFrame\\ReadyCheck-Ready",
    )?;
    g.set(
        "READY_CHECK_WAITING_TEXTURE",
        "Interface\\RaidFrame\\ReadyCheck-Waiting",
    )?;
    g.set(
        "CHARACTER_PLUS_TEXTURE",
        "Interface\\Buttons\\UI-PlusButton-UP",
    )?;
    g.set(
        "CHARACTER_MINUS_TEXTURE",
        "Interface\\Buttons\\UI-MinusButton-UP",
    )?;

    // ---- unit identity ----------------------------------------------------

    // `UnitNameUnmodified(unit)` → name, surname: `UnitName` without custom-name overlays. 1.12
    // has no custom-name layer and this client none either, so the stock answer *is* the
    // unmodified one. AceDB builds its profile keys off the first value at load.
    g.set(
        "UnitNameUnmodified",
        lua.create_function(|lua, args: MultiValue| stock(lua, "UnitName", args))?,
    )?;

    // `UnitIsGroupLeader(unit[, groupType])`: the same predicate `UnitIsPartyLeader` carries —
    // the leader flag on the snapshot, or the party's leader guid. The `groupType` second form is
    // dropped: 1.12 has one group shape.
    g.set(
        "UnitIsGroupLeader",
        lua.create_function(|lua, args: MultiValue| {
            let token = unit_arg(lua, &args)?;
            let model = lua.app_data_ref::<Model>().expect("model app_data");
            let by_flag = model.unit(&token).is_some_and(|u| u.group_leader);
            let guid = model.unit(&token).map_or(0, |u| u.guid);
            Ok(by_flag || guid == model.party.leader_guid)
        })?,
    )?;

    // `UnitHealthPercent(unit[, addDisplayRange][, curve])` / `UnitPowerPercent(unit[,
    // powerType][, addDisplayRange][, curve])`. The modern base answer is a 0..1 **fraction**;
    // a curve as the last argument transforms it, and the only curve any caller here passes is
    // `CurveConstants.ScaleTo100` — percent of max, the fraction times a hundred. The modern
    // parameters before the curve are not read.
    g.set(
        "UnitHealthPercent",
        lua.create_function(|lua, args: MultiValue| {
            let args2 = args.clone();
            let curve = args.clone().into_iter().last();
            let health = stock_num(lua, "UnitHealth", args)?;
            let max = stock_num(lua, "UnitHealthMax", args2)?;
            let fraction = if max > 0.0 { health / max } else { 0.0 };
            Ok(scale_curve(curve, fraction))
        })?,
    )?;

    // `UnitPowerPercent(unit[, powerType][, addDisplayRange][, curve])`: the same shape, over
    // the unit's power (the given type, or its own when the type is absent).
    g.set(
        "UnitPowerPercent",
        lua.create_function(|lua, args: MultiValue| {
            let args2 = args.clone();
            let curve = args.clone().into_iter().last();
            let power = stock_num(lua, "UnitPower", args)?;
            let max = stock_num(lua, "UnitPowerMax", args2)?;
            let fraction = if max > 0.0 { power / max } else { 0.0 };
            Ok(scale_curve(curve, fraction))
        })?,
    )?;

    // `UnitStagger(unit)`: the monk stagger pool. No monks' mechanic on 1.12; the reference
    // answers 0 for every unit that is not a monk, which is every unit here.
    g.set(
        "UnitStagger",
        lua.create_function(|_lua, _args: MultiValue| Ok(0i64))?,
    )?;

    // `UnitIsTapDenied(unit)` → tapped by someone else, so loot and kill credit are denied.
    // `UnitIsTapped` carries it: tapped, and the second value (where the client's shape has one)
    // is not ours.
    g.set(
        "UnitIsTapDenied",
        lua.create_function(|lua, args: MultiValue| {
            let values = stock(lua, "UnitIsTapped", args)?;
            let mut it = values.into_iter();
            let tapped = matches!(it.next(), Some(Value::Boolean(true)));
            if !tapped {
                return Ok(false);
            }
            Ok(!matches!(it.next(), Some(Value::Boolean(true))))
        })?,
    )?;

    // `UnitHasVehicleUI(unit)` → false: 1.12 has no vehicle UI, and no unit here is ever in one.
    g.set(
        "UnitHasVehicleUI",
        lua.create_function(|_lua, _args: MultiValue| Ok(false))?,
    )?;

    // `UnitPhaseReason(unit)` → nil: a phase reason (phasing / war-mode sharding) is a
    // sharded-realm concept; every unit here is in the same phase, which is the nil answer.
    g.set(
        "UnitPhaseReason",
        lua.create_function(|_lua, _args: MultiValue| Ok(Value::Nil))?,
    )?;

    // `UnitInOtherParty(unit)` → false: cross-realm multi-party sharding does not exist here.
    g.set(
        "UnitInOtherParty",
        lua.create_function(|_lua, _args: MultiValue| Ok(false))?,
    )?;

    // ---- group / roster ----------------------------------------------------

    // `GetCurrentRegion()` / `GetCurrentRegionName()`: the realm region, numbered the modern
    // way (1 US, 2 KR, 3 EU, 4 TW, 5 CN). There is no region registry to ask, so the answer is
    // the locale's region — the same mapping the reference's region table draws — with US as the
    // fallback for anything unnamed. AceDB reads both at file scope to build its profile keys.
    g.set(
        "GetCurrentRegionName",
        lua.create_function(|lua, _args: MultiValue| {
            let locale: String = stock(lua, "GetLocale", MultiValue::new())?
                .into_iter()
                .next()
                .and_then(|v| match v {
                    Value::String(s) => Some(s.to_string_lossy().to_string()),
                    _ => None,
                })
                .unwrap_or_else(|| "enUS".to_string());
            Ok(match locale.as_str() {
                "zhCN" => "CN",
                "zhTW" => "TW",
                "koKR" => "KR",
                "deDE" | "frFR" | "esES" | "esMX" | "itIT" | "ptBR" | "ruRU" => "EU",
                _ => "US",
            }
            .to_string())
        })?,
    )?;
    g.set(
        "GetCurrentRegion",
        lua.create_function(|lua, _args: MultiValue| {
            let f: Function = lua.globals().get("GetCurrentRegionName")?;
            let name: String = f.call(())?;
            Ok(match name.as_str() {
                "KR" => 2i64,
                "EU" => 3,
                "TW" => 4,
                "CN" => 5,
                _ => 1,
            })
        })?,
    )?;

    // `GetNumGroupMembers()` → members in the group, the player included for a party. 1.12's own
    // getters answer raid count and party count (excluding the player); the modern one answers a
    // number — Grid2 compares it with `> 0` unguarded (`GridRoster.lua:390`) — and 0 outside a
    // group.
    g.set(
        "GetNumGroupMembers",
        lua.create_function(|lua, _args: MultiValue| {
            if stock_bool(lua, "IsInRaid", MultiValue::new())? {
                stock_int(lua, "GetNumRaidMembers", MultiValue::new())
            } else if stock_bool(lua, "IsInGroup", MultiValue::new())? {
                Ok(stock_int(lua, "GetNumPartyMembers", MultiValue::new())? + 1)
            } else {
                Ok(0)
            }
        })?,
    )?;

    // `GetNumSubgroupMembers([includePlayer])` → the subgroup's members, player excluded by
    // default. The party answer is `GetNumPartyMembers`; a raid subgroup's own count is 1.12
    // roster state this client does not track, so the party count stands in — the only caller
    // here reads it for the party/solo shapes (`GridGroupHeaders.lua`'s `GetGroupType`).
    g.set(
        "GetNumSubgroupMembers",
        lua.create_function(|lua, mut args: MultiValue| {
            let _include_player = args.pop_front();
            stock_int(lua, "GetNumPartyMembers", MultiValue::new())
        })?,
    )?;

    // `GetPartyAssignment(assignment[, unit])` → false: raid role assignments (main tank /
    // main assist) are 1.12 roster state nobody tracks, so nothing is ever assigned.
    g.set(
        "GetPartyAssignment",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(false))?,
    )?;

    // `GetReadyCheckStatus(unit[, name])` → nil: no ready-check session exists to be a member of,
    // which is the "answered none" answer.
    g.set(
        "GetReadyCheckStatus",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(Value::Nil))?,
    )?;

    // ---- heal prediction / absorbs (honest zeros) --------------------------

    // The family reads heals-in-flight and absorb pools off the wire, which 1.12's protocol does
    // not carry. Zero is the honest answer: an indicator driven by them stays empty, exactly as
    // it would when nobody is casting on the unit.

    // `UnitGetIncomingHeals(unit[, fromUnit])` → 0.
    g.set(
        "UnitGetIncomingHeals",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(0i64))?,
    )?;

    // `UnitGetTotalAbsorbs(unit)` → 0.
    g.set(
        "UnitGetTotalAbsorbs",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(0i64))?,
    )?;

    // `UnitGetTotalHealAbsorbs(unit)` → 0.
    g.set(
        "UnitGetTotalHealAbsorbs",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(0i64))?,
    )?;

    // `UnitGetDetailedHealPrediction(unit[, fromUnit][, calculator])` → nil: no detailed table
    // when there is no heal data to detail it from.
    g.set(
        "UnitGetDetailedHealPrediction",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(Value::Nil))?,
    )?;

    // `CreateUnitHealPredictionCalculator()` → an opaque, stateless calculator. `StatusHealth.lua`
    // makes one at file scope and hands it back into `UnitGetDetailedHealPrediction`; with that
    // answering nil, the calculator is a token nothing reads. Its tuning setters are accepted
    // and change nothing, the same honest no-op the registrations above use.
    g.set(
        "CreateUnitHealPredictionCalculator",
        lua.create_function(|lua, _args: MultiValue| {
            let calc = lua.create_table()?;
            for name in ["SetDamageAbsorbClampMode", "SetHealAbsorbMode"] {
                calc.set(name, lua.create_function(|_, _args: MultiValue| Ok(()))?)?;
            }
            Ok(Value::Table(calc))
        })?,
    )?;

    // `UnitGetTotalModifiedMaxHealthPercent(unit)` → 100: no health modification on 1.12's wire,
    // and 100% of max is what an unmodified max health is.
    g.set(
        "UnitGetTotalModifiedMaxHealthPercent",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(100.0))?,
    )?;

    // ---- unit watch --------------------------------------------------------

    // The registry: weak keys (a released frame must not pin its entry), value is the
    // `includeState` flag the two-argument form carries.
    let watches = lua.create_table()?;
    watches.set_metatable(Some({
        let mt = lua.create_table()?;
        mt.set("__mode", "k")?;
        mt
    }))?;
    lua.set_named_registry_value("__benilla_unit_watch", watches.clone())?;

    g.set(
        "RegisterUnitWatch",
        lua.create_function(|_lua, (frame, state): (Value, Option<Value>)| {
            let watches: Table = _lua.named_registry_value("__benilla_unit_watch")?;
            if !matches!(frame, Value::Table(_) | Value::UserData(_)) {
                return Err(mlua::Error::runtime(
                    "Usage: RegisterUnitWatch(frame[, state])",
                ));
            }
            watches.set(
                frame,
                state
                    .map(|v| matches!(v, Value::Boolean(true)))
                    .unwrap_or(false),
            )?;
            Ok(())
        })?,
    )?;

    g.set(
        "UnregisterUnitWatch",
        lua.create_function(|lua, frame: Value| {
            let watches: Table = lua.named_registry_value("__benilla_unit_watch")?;
            watches.set(frame, Value::Nil)
        })?,
    )?;

    g.set(
        "UnitWatchRegistered",
        lua.create_function(|lua, frame: Value| {
            let watches: Table = lua.named_registry_value("__benilla_unit_watch")?;
            let v: Value = watches.get(frame)?;
            Ok(!matches!(v, Value::Nil))
        })?,
    )?;

    // ---- the small namespaces ----------------------------------------------

    // `C_SpecializationInfo`: GridRoster captures both getters at file scope unconditionally
    // (`GridRoster.lua:45`), even though it takes the era branch off them. No specializations on
    // 1.12: none to count, none to answer.
    let spec = lua.create_table()?;
    spec.set(
        "GetSpecialization",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(Value::Nil))?,
    )?;
    spec.set(
        "GetNumSpecializations",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(0i64))?,
    )?;
    g.set("C_SpecializationInfo", spec)?;

    // `C_Secrets.ShouldAurasBeSecret()` → false: secret values are a retail combat-log redaction
    // layer; nothing here is ever secret.
    let secrets = lua.create_table()?;
    secrets.set(
        "ShouldAurasBeSecret",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(false))?,
    )?;
    g.set("C_Secrets", secrets)?;

    // `C_GameRules.IsGameRuleActive(rule)` → false: AceDB asks only when the server advertises
    // regional-unique names, which this client never does, so the RP/PvP/Hardcore rulesets are
    // all inactive. `Enum.GameRule` carries the keys AceDB indexes.
    let game_rules = lua.create_table()?;
    game_rules.set(
        "IsGameRuleActive",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(false))?,
    )?;
    g.set("C_GameRules", game_rules)?;

    let game_rule = lua.create_table()?;
    game_rule.set("RPRuleset", 1)?;
    game_rule.set("PvPRuleset", 2)?;
    game_rule.set("HardcoreRuleset", 3)?;
    let enumeration: Table = g.get("Enum")?;
    enumeration.set("GameRule", game_rule)?;

    // `C_PartyInfo.GetLootMethod()` → method, partyID, raidID: the three values Grid2's
    // StatusRole reads. The method forwards to the stock global's own answer (the same loot
    // state the stock UI draws); the master's slot ids are 1.12 roster state tracked as names,
    // so they answer nil and the caller falls through to its own master walk.
    let party = lua.create_table()?;
    party.set(
        "GetLootMethod",
        lua.create_function(|lua, _args: MultiValue| {
            let method = stock(lua, "GetLootMethod", MultiValue::new())?
                .into_iter()
                .next()
                .unwrap_or(Value::Nil);
            Ok((method, Value::Nil, Value::Nil))
        })?,
    )?;
    g.set("C_PartyInfo", party)?;

    // `C_PvP.IsSoloRBG()` → false: no solo-rated-battleground queue exists to be in.
    let pvp = lua.create_table()?;
    pvp.set(
        "IsSoloRBG",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(false))?,
    )?;
    g.set("C_PvP", pvp)?;

    // `C_IncomingSummon`: summon-offer state. 1.12's summon flow has no per-unit offer table the
    // roster can poll, so every unit answers "no pending summon".
    let summon = lua.create_table()?;
    summon.set(
        "HasIncomingSummon",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(false))?,
    )?;
    summon.set(
        "IncomingSummonStatus",
        lua.create_function(|_lua, mut _args: MultiValue| Ok(Value::Nil))?,
    )?;
    g.set("C_IncomingSummon", summon)?;

    // `C_CurveUtil`: the color-curve objects the alpha indicator blends with. Grid2 captures
    // `EvaluateColorValueFromBoolean` at file scope (`modules/IndicatorAlpha.lua:4`), so the
    // table must exist at load. A curve is an opaque table — Grid2 only moves curves between its
    // own status objects and this evaluator; no curve method is ever called on one.
    let curve_util = lua.create_table()?;
    curve_util.set(
        "CreateColorCurve",
        lua.create_function(|lua, _args: MultiValue| lua.create_table().map(Value::Table))?,
    )?;
    curve_util.set(
        "EvaluateColorValueFromBoolean",
        lua.create_function(|_lua, (value, a_true, a_false): (Value, Value, Value)| {
            // `value` is the status state: a boolean in the era build, a curve object only
            // where the setup editor built one (which this evaluator then treats as "on").
            let on = !matches!(
                value,
                Value::Nil | Value::Boolean(false) | Value::Integer(0) | Value::Number(0.0)
            );
            Ok(if on { a_true } else { a_false })
        })?,
    )?;
    g.set("C_CurveUtil", curve_util)?;

    // `CurveConstants.ScaleTo100`: the built-in curve the percent getters take as their last
    // argument to turn the 0..1 fraction into a 0..100 percent. It is opaque — the identity the
    // percent getters test, and a token callers may stash — with no methods of its own read
    // anywhere in the corpus.
    let scale_to_100 = lua.create_table()?;
    SCALE_TO_100.with(|c| *c.borrow_mut() = Some(scale_to_100.clone()));
    let curve_constants = lua.create_table()?;
    curve_constants.set("ScaleTo100", scale_to_100)?;
    g.set("CurveConstants", curve_constants)?;

    Ok(())
}
