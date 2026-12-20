use mavlink::Message;
use mavlink_transport::gse::MavMessage;

fn main() {
    println!(
        "GSE_RELAY_STATUS ID: {:?}",
        MavMessage::message_id_from_name("GSE_RELAY_STATUS")
    );
}
