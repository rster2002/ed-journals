use crate::state::{EventSink, SinkResult};
use ed_journals::logs::{LogEvent, LogEventContent};
use ed_journals::materials::Material;
use std::collections::HashMap;
use std::ops::Add;

pub struct MaterialState {
    materials: HashMap<Material, u16>,
}

impl EventSink for MaterialState {
    fn sink_log(&mut self, log_event: &LogEvent) -> SinkResult {
        match &log_event.content {
            LogEventContent::Materials(materials) => {
                let list = materials
                    .raw
                    .iter()
                    .chain(materials.encoded.iter())
                    .chain(materials.manufactured.iter());

                for material in list {
                    self.materials
                        .entry(material.name.clone())
                        .and_modify(|e| *e = material.count)
                        .or_insert(material.count);
                }

                SinkResult::Accepted
            }
            LogEventContent::MaterialCollected(collected_event) => {
                self.materials
                    .entry(collected_event.name.clone())
                    .and_modify(|e| *e = collected_event.count)
                    .or_insert(collected_event.count);

                SinkResult::Accepted
            }
            LogEventContent::MaterialTrade(trade_event) => {
                self.materials
                    .entry(trade_event.paid.material.clone())
                    .and_modify(|e| *e = e.saturating_sub(trade_event.paid.quantity))
                    .or_insert(0);

                self.materials
                    .entry(trade_event.received.material.clone())
                    .and_modify(|e| {
                        *e = e
                            .add(trade_event.received.quantity)
                            .min(trade_event.received.material.grade().grade_storage_limit())
                    })
                    .or_insert(trade_event.paid.quantity);

                SinkResult::Accepted
            }
            _ => SinkResult::Ignored,
        }
    }
}
