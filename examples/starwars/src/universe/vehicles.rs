//! Vehicles.
use std::sync::Arc;

use viaduct::tenant_api::context::Context;
use viaduct::tenant_api::resolver::{FieldResolver, NodeResolver};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use crate::common::{invalid, now, page_size, strings, Catalog};
use crate::schema::{query, Vehicle};

/// A vehicle as the database has it.
pub struct VehicleData {
    name: &'static str,
    model: &'static str,
    vehicle_class: &'static str,
    manufacturers: &'static [&'static str],
    cost_in_credits: f64,
    length: f64,
    crew: &'static str,
    passengers: &'static str,
    max_atmosphering_speed: i32,
    cargo_capacity: f64,
    consumables: &'static str,
    created: String,
}

/// The vehicles by ID.
pub fn data() -> Catalog<VehicleData> {
    let speeder_bike = VehicleData {
        name: "Speeder bike",
        model: "74-Z speeder bike",
        vehicle_class: "speeder",
        manufacturers: &["Aratech Repulsor Company"],
        cost_in_credits: 8000.0,
        length: 3.0,
        crew: "1",
        passengers: "1",
        max_atmosphering_speed: 360,
        cargo_capacity: 4.0,
        consumables: "1 day",
        created: now(),
    };
    [("1", speeder_bike)].into()
}

/// The vehicle as the type of the schema.
fn to_graphql(ctx: &Context, id: &str, data: &VehicleData) -> Result<Vehicle> {
    Vehicle::builder(ctx)
        .id(ctx.global_id_for(id))
        .name(data.name)
        .model(data.model)
        .vehicle_class(data.vehicle_class)
        .manufacturers(strings(data.manufacturers))
        .cost_in_credits(data.cost_in_credits)
        .length(data.length)
        .crew(data.crew)
        .passengers(data.passengers)
        .max_atmosphering_speed(data.max_atmosphering_speed)
        .cargo_capacity(data.cargo_capacity)
        .consumables(data.consumables)
        .created(data.created.clone())
        .edited(data.created.clone())
        .build()
}

struct VehicleNode {
    vehicles: Arc<Catalog<VehicleData>>,
}
#[resolver(vehicles)]
impl NodeResolver<Vehicle> for VehicleNode {
    async fn resolve(&self, ctx: NodeContext<Vehicle>) -> Result<Vehicle> {
        let id = ctx.id().internal_id();
        let data = self.vehicles.get(id).ok_or_else(|| invalid(format!("Vehicle with ID {id} not found")))?;
        to_graphql(&ctx, id, data)
    }
}

struct AllVehicles {
    vehicles: Arc<Catalog<VehicleData>>,
}
#[resolver(vehicles)]
impl FieldResolver<query::AllVehicles> for AllVehicles {
    async fn resolve(&self, ctx: FieldContext<query::AllVehicles>) -> Result<Option<Vec<Option<Vehicle>>>> {
        let vehicles = self.vehicles.all().into_iter().take(page_size(ctx.arguments().limit()?)?);
        vehicles.map(|(id, data)| to_graphql(&ctx, id, data).map(Some)).collect::<Result<_>>().map(Some)
    }
}
