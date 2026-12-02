//! Coordinated rides use terrain routes for both the passenger and carrier.
//! Plans are rebuilt from cargo and the visible board; no hidden mission state
//! is needed in saves, and an empty carrier can go back for another passenger.
use super::*;
use super::navigation::DistanceField;
use std::sync::Arc;

type Pos = (i32, i32);
const TURN: u32 = 60;

fn position(unit: &UnitInfo) -> Pos { (unit.pos.x, unit.pos.y) }
fn adjacent((x, y): Pos) -> [Pos; 4] { [(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)] }
fn ready(unit: &UnitInfo) -> bool { !unit.unit.moved && !unit.unit.exhausted }

/// A turn-normalized route lets a slow walker compare a ride with walking.
/// Unloading always costs a turn: passengers cannot act on their landing turn.
struct Delivery {
    walk: Arc<DistanceField>,
    ride: DistanceField,
    landings: HashMap<Pos, (u32, Pos)>,
    walk_step: u32,
}

pub(super) struct Routes<'a> {
    analysis: &'a GameAnalysis,
    map: &'a GameMap,
    co: &'a CoBonuses,
    weather: &'a Weather,
    data: &'a GameData,
    deliveries: HashMap<(UnitType, UnitType, bool), Delivery>,
    objectives: HashMap<(UnitType, bool), Arc<DistanceField>>,
    forward: HashMap<(Entity, Pos, UnitType), Arc<DistanceField>>,
}

impl<'a> Routes<'a> {
    pub(super) fn new(analysis: &'a GameAnalysis, map: &'a GameMap, co: &'a CoBonuses,
        weather: &'a Weather, data: &'a GameData) -> Self {
        Self { analysis, map, co, weather, data, deliveries: HashMap::new(), objectives: HashMap::new(), forward: HashMap::new() }
    }

    fn step(&self, kind: UnitType) -> u32 {
        TURN.div_ceil(self.co.total_movement(kind, self.weather, self.data).max(1))
    }

    fn delivery(&mut self, carrier: &UnitInfo, passenger: &UnitInfo) -> &Delivery {
        let key = (carrier.unit_type, passenger.unit_type, passenger.unit.ammo > 0);
        if !self.deliveries.contains_key(&key) {
            let stats = self.data.unit_stats(passenger.unit_type);
            let walk = self.objectives.entry((passenger.unit_type, passenger.unit.ammo > 0)).or_insert_with(|| Arc::new(
                if stats.can_capture && !self.analysis.capturable_tiles.is_empty() {
                    DistanceField::new(self.analysis.capturable_tiles.iter().map(|t| (t.pos.x, t.pos.y)),
                        self.map, stats.class, self.co.mods.flat_terrain_cost, self.data)
                } else {
                    MovementRoutes::new(passenger, self.analysis, self.map, self.co, self.data).into_objectives(false)
                })).clone();
            let walk_step = self.step(passenger.unit_type);
            let class = self.data.unit_class(carrier.unit_type);
            let mut landings = HashMap::new();
            for y in 0..self.map.height as i32 { for x in 0..self.map.width as i32 {
                if !self.data.is_passable(self.map.get(x, y).unwrap(), class) { continue; }
                // Long routes ignore temporary occupants, but a landing needs
                // a known free tile. Execution checks unseen occupants too.
                if let Some((cost, drop)) = adjacent((x, y)).into_iter()
                    .filter(|p| !self.analysis.unit_positions.contains_key(p))
                    .filter_map(|p| walk.distance(p).map(|d| (d * walk_step + TURN, p)))
                    .min() {
                    landings.insert((x, y), (cost, drop));
                }
            }}
            let ride = DistanceField::weighted(landings.iter().map(|(&p, &(cost, _))| (p, cost)),
                self.map, class, self.co.mods.flat_terrain_cost, self.data, self.step(carrier.unit_type));
            self.deliveries.insert(key, Delivery { walk, ride, landings, walk_step });
        }
        &self.deliveries[&key]
    }

    fn from(&mut self, unit: &UnitInfo) -> Arc<DistanceField> {
        self.forward.entry((unit.entity, position(unit), unit.unit_type)).or_insert_with(|| Arc::new(
            DistanceField::from_start(position(unit), self.map, self.data.unit_class(unit.unit_type),
                self.co.mods.flat_terrain_cost, self.data))).clone()
    }

    fn moves(&self, unit: &UnitInfo) -> Vec<Pos> {
        if !ready(unit) { return vec![position(unit)]; }
        let budget = effective_movement(self.co.total_movement(unit.unit_type, self.weather, self.data), unit.unit.stamina);
        let (moves, _) = super::super::calculate_movement_range_with_rules(&unit.pos, budget, self.map,
            &self.analysis.blockers_for_us(), self.data.unit_class(unit.unit_type), self.co.mods.flat_terrain_cost, self.data);
        let mut moves: Vec<_> = moves.into_iter().filter(|p| *p == position(unit) || !self.analysis.unit_positions.contains_key(p)).collect();
        moves.sort_unstable();
        moves
    }
}

struct Pickup {
    passenger: Entity,
    meeting: Pos,
    score: i64,
}

fn eligible(carrier: &UnitInfo, passenger: &UnitInfo, routes: &Routes, require_ready: bool) -> bool {
    carrier.entity != passenger.entity && (!require_ready || ready(passenger))
        && passenger.unit.cargo.is_empty() // CargoUnit cannot contain nested cargo.
        && carrier.unit.can_carry(passenger.unit_type, routes.data)
        && (routes.data.unit_stats(passenger.unit_type).can_capture || routes.data.unit_stats(passenger.unit_type).attack > 0)
        // Finish a capture, and never turn a garrison on a contested property into cargo.
        && !routes.analysis.capturable_tiles.iter().any(|t| (t.pos.x, t.pos.y) == position(passenger))
}

fn pickup(carrier: &UnitInfo, routes: &mut Routes, assigned: &HashSet<Entity>,
    reserved: &HashSet<Pos>, require_ready: bool, current_only: bool) -> Option<Pickup> {
    pickups(carrier, routes, assigned, reserved, require_ready, current_only).into_iter()
        .reduce(|best, pick| if pick.score > best.score { pick } else { best })
}

fn pickups(carrier: &UnitInfo, routes: &mut Routes, assigned: &HashSet<Entity>,
    reserved: &HashSet<Pos>, require_ready: bool, current_only: bool) -> Vec<Pickup> {
    let carrier_cost = routes.from(carrier);
    let carrier_step = routes.step(carrier.unit_type);
    let mut candidates = Vec::new();
    for passenger in &routes.analysis.ai_units {
        if assigned.contains(&passenger.entity) || !eligible(carrier, passenger, routes, require_ready) { continue; }
        let mut best: Option<Pickup> = None;
        let passenger_cost = routes.from(passenger);
        let passenger_budget = effective_movement(routes.co.total_movement(passenger.unit_type, routes.weather, routes.data), passenger.unit.stamina);
        let occupied = &routes.analysis.unit_positions;
        let width = routes.map.width as i32;
        let height = routes.map.height as i32;
        let delivery = routes.delivery(carrier, passenger);
        let direct = delivery.walk.distance(position(passenger)).map(|d| d * delivery.walk_step);
        for y in 0..height { for x in 0..width {
            let meeting = (x, y);
            if (current_only && meeting != position(carrier)) || reserved.contains(&meeting)
                || occupied.get(&meeting).is_some_and(|e| *e != carrier.entity) { continue; }
            let Some(pickup_walk) = passenger_cost.distance(meeting) else { continue; };
            if pickup_walk > passenger.unit.stamina || (current_only && pickup_walk > passenger_budget) { continue; }
            let Some(pickup_ride) = carrier_cost.distance(meeting) else { continue; };
            if pickup_ride > carrier.unit.stamina { continue; }
            let Some(deliver) = delivery.ride.distance(meeting) else { continue; };
            let trip = (pickup_walk * delivery.walk_step).max(pickup_ride * carrier_step) + deliver;
            // A short walk is better than boarding and losing a landing turn.
            if direct.is_some_and(|walk| trip + TURN > walk) { continue; }
            let score = direct.map_or(1200, |walk| walk as i64) - trip as i64;
            if best.as_ref().is_none_or(|old| score > old.score) {
                best = Some(Pickup { passenger: passenger.entity, meeting, score });
            }
        }}
        if let Some(pick) = best { candidates.push(pick); }
    }
    candidates
}

/// Transport orders precede ordinary combat orders. A rendezvous reserves both
/// participants and its tiles, so neither is reassigned halfway through pickup.
pub(super) fn plan(analysis: &GameAnalysis, influence: &InfluenceMaps, map: &GameMap,
    co: &CoBonuses, weather: &Weather, data: &GameData) -> Vec<PlannedAction> {
    let mut routes = Routes::new(analysis, map, co, weather, data);
    let mut actions = Vec::new();
    let mut assigned = HashSet::new();
    let mut reserved = HashSet::new();
    let mut carriers: Vec<_> = analysis.ai_units.iter().filter(|u| u.unit.is_transport(data)).collect();
    carriers.sort_by_key(|u| (u.unit.cargo.is_empty(), u.entity));
    for carrier in carriers {
        if assigned.contains(&carrier.entity) { continue; }
        // A carrier already at a useful landing can release its passengers
        // before returning for fuel. It must not start another pickup trip.
        let low_fuel = carrier.unit.stamina <= data.unit_stats(carrier.unit_type).max_stamina / 3;
        // Fill a spare berth only when the passenger can board here now.
        // An exhausted carrier can still accept a passenger, just as for a human.
        let current_only = !ready(carrier) || !carrier.unit.cargo.is_empty();
        if let Some(pick) = (!low_fuel).then(|| pickup(carrier, &mut routes, &assigned, &reserved, true, current_only)).flatten() {
            let passenger = analysis.ai_units.iter().find(|u| u.entity == pick.passenger).unwrap();
            let carrier_moves = routes.moves(carrier);
            let distance = DistanceField::new([pick.meeting], map, data.unit_class(carrier.unit_type), co.mods.flat_terrain_cost, data);
            let stop = carrier_moves.into_iter().filter(|p| !reserved.contains(p))
                .filter_map(|p| distance.distance(p).map(|d| (d, p))).min().map(|(_, p)| p);
            let Some(stop) = stop else { continue; };
            let passenger_moves = routes.moves(passenger);
            let to_stop = routes.from(passenger).distance(stop);
            let budget = effective_movement(co.total_movement(passenger.unit_type, weather, data), passenger.unit.stamina);
            let board = to_stop.is_some_and(|d| d <= budget)
                && find_path(IVec2::from(position(passenger)), IVec2::from(stop), map, &analysis.blockers_for_us().keys().copied().collect(),
                    data.unit_class(passenger.unit_type), co.mods.flat_terrain_cost, data)
                    .is_some_and(|path| path.iter().skip(1).map(|p| data.step_cost(map.get(p.x, p.y).unwrap(),
                        data.unit_class(passenger.unit_type), co.mods.flat_terrain_cost)).sum::<u32>() <= budget);
            if stop != position(carrier) {
                actions.push(order(carrier.entity, AiAction::Move { move_to: stop }));
            }
            assigned.insert(carrier.entity);
            reserved.insert(stop);
            if board {
                actions.push(order(passenger.entity, AiAction::Board { move_to: stop, transport: carrier.entity }));
                assigned.insert(passenger.entity);
            } else {
                let distance = DistanceField::new([pick.meeting], map, data.unit_class(passenger.unit_type), co.mods.flat_terrain_cost, data);
                if let Some((_, end)) = passenger_moves.into_iter().filter(|p| !reserved.contains(p))
                    .filter_map(|p| distance.distance(p).map(|d| (d, p))).min() {
                    actions.push(order(passenger.entity, AiAction::Move { move_to: end }));
                    assigned.insert(passenger.entity);
                    reserved.insert(end);
                }
                // Hold the rendezvous instead of leaving on a normal move.
                if stop == position(carrier) && ready(carrier) {
                    actions.push(order(carrier.entity, AiAction::Wait));
                }
            }
            continue;
        }
        if !ready(carrier) || carrier.unit.cargo.is_empty() { continue; }
        let moves = if low_fuel { vec![position(carrier)] } else { routes.moves(carrier) };
        // Pick a useful delivery for any passenger, then unload everyone who
        // also benefits from this stop. Remaining cargo stays aboard.
        let mut best: Option<(f32, Pos)> = None;
        for cargo in &carrier.unit.cargo {
            let passenger = cargo_info(carrier, cargo, data);
            let delivery = routes.delivery(carrier, &passenger);
            for &p in &moves {
                if reserved.contains(&p) { continue; }
                let Some(cost) = delivery.ride.distance(p) else { continue; };
                let score = cost as f32 + influence.get_threat(p.0, p.1) * 0.25;
                if best.is_none_or(|(old, _)| score < old) { best = Some((score, p)); }
            }
        }
        let Some((_, stop)) = best else { continue; };
        let mut drops = Vec::new();
        for (index, cargo) in carrier.unit.cargo.iter().enumerate().rev() {
            let passenger = cargo_info(carrier, cargo, data);
            let delivery = routes.delivery(carrier, &passenger);
            let Some(&(cost, _)) = delivery.landings.get(&stop) else { continue; };
            if !low_fuel && delivery.ride.distance(stop) != Some(cost) { continue; }
            if let Some((_, drop)) = adjacent(stop).into_iter()
                .filter(|p| !analysis.unit_positions.contains_key(p) && !reserved.contains(p))
                .filter_map(|p| delivery.walk.distance(p).map(|d| (d, p))).min() {
                reserved.insert(drop);
                drops.push((index, drop));
            }
        }
        if low_fuel && drops.is_empty() { continue; } // Ordinary movement seeks supplies.
        let action = if drops.is_empty() { AiAction::Move { move_to: stop } }
            else { AiAction::Unload { move_to: stop, drops } };
        actions.push(order(carrier.entity, action));
        reserved.insert(stop);
        assigned.insert(carrier.entity);
    }
    actions
}

fn order(unit: Entity, action: AiAction) -> PlannedAction { PlannedAction { unit, action, priority: 0.0 } }

pub(super) fn finish(entity: Entity, action: AiAction, commands: &mut Commands,
    units: &Query<(Entity, &mut GridPosition, &Transform, &FactionMember, &mut Unit)>,
    map: &GameMap, data: &GameData, events: &mut AiEvents) {
    let Ok((_, pos, transform, faction, unit)) = units.get(entity) else { return; };
    match action {
        AiAction::Board { move_to, transport } => {
            if units.get(transport).is_ok_and(|(_, p, _, f, carrier)|
                (p.x, p.y) == move_to && f.faction == faction.faction
                    && unit.cargo.is_empty() && carrier.can_carry(unit.unit_type, data)) {
                events.loads.write(super::super::LoadEvent { transport_pos: move_to, passenger: entity });
            } else {
                // If a stale order lost its carrier, return the visual to the
                // still-reserved logical tile. Travel already spent its action.
                let route = route_waypoints(None, IVec2::new(pos.x, pos.y), IVec2::new(pos.x, pos.y), transform.translation.y, map);
                if let Some(&translation) = route.last() { commands.entity(entity).insert(Transform { translation, ..*transform }); }
            }
        }
        AiAction::Unload { move_to, mut drops } => {
            if (pos.x, pos.y) != move_to { return; }
            let mut occupied: HashSet<_> = units.iter().map(|(_, p, ..)| (p.x, p.y)).collect();
            drops.sort_by_key(|(index, _)| std::cmp::Reverse(*index));
            let mut indices = HashSet::new();
            for (index, drop) in drops {
                let Some(cargo) = unit.cargo.get(index) else { continue; };
                if !indices.insert(index) || !adjacent(move_to).contains(&drop)
                    || !map.get(drop.0, drop.1).is_some_and(|t| data.is_passable(t, data.unit_class(cargo.unit_type)))
                    || !occupied.insert(drop) { continue; }
                events.unloads.write(super::super::UnloadEvent { transport: entity, cargo_index: index, position: drop });
            }
        }
        _ => {}
    }
}

fn cargo_info(carrier: &UnitInfo, cargo: &super::super::CargoUnit, data: &GameData) -> UnitInfo {
    UnitInfo { entity: carrier.entity, pos: carrier.pos, unit: cargo.to_unit(), unit_type: cargo.unit_type,
        hp_percent: cargo.hp as f32 / data.unit_stats(cargo.unit_type).max_hp as f32,
        value: data.unit_stats(cargo.unit_type).cost, is_indirect: data.unit_stats(cargo.unit_type).attack_range.0 > 1,
        co: carrier.co.clone() }
}

/// Only recruit a noncombatant when this particular factory has a useful
/// pickup and delivery route. Account for existing berths and this turn's buys.
impl Routes<'_> {
    pub(super) fn recruitment(&mut self, building: Terrain, pos: Pos,
        built: &HashMap<UnitType, usize>) -> Vec<(UnitType, f32)> {
        let (analysis, co, data) = (self.analysis, self.co, self.data);
        let mut result = Vec::new();
        for kind in data.buildable_units(building) {
            let stats = data.unit_stats(kind);
            if stats.capacity == 0 { continue; }
            let carrier = UnitInfo { entity: Entity::PLACEHOLDER, pos: GridPosition::new(pos.0, pos.1),
                unit: Unit::new(kind, data), unit_type: kind, hp_percent: 1.0, value: stats.cost,
                is_indirect: false, co: co.clone() };
            // Only troops whose journey actually benefits from this factory's
            // carrier create demand. Nearby walkers and unreachable islands
            // used to inflate demand long after enough berths existed.
            let demand = pickups(&carrier, self, &HashSet::new(), &HashSet::new(), false, false);
            let available = demand.len();
            if available == 0 { continue; }
            let capacity: usize = analysis.ai_units.iter().filter(|u| u.unit_type == kind)
                .filter(|u| !u.unit.cargo.is_empty() || pickup(u, self, &HashSet::new(), &HashSet::new(), false, false).is_some())
                .map(|_| stats.capacity as usize).sum::<usize>()
                + built.get(&kind).copied().unwrap_or(0) * stats.capacity as usize;
            if available <= capacity { continue; }
            let best_score = demand.iter().map(|pick| pick.score).max().unwrap();
            result.push((kind, if best_score >= 600 { 125.0 } else { 80.0 }));
        }
        result
    }
}
