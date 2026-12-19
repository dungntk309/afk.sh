//! Decisions for the offline browser outbox. The worker owns the database
//! transaction and the network, and passes operation IDs rather than secrets.
use serde_json::{json, Value};

pub fn decide(r: &Value) -> Option<Value> {
    let linked = r["linked"] == true;
    let conflict = r["conflict"] == true;
    let pending = r["pending"].as_str();
    let cmd = r["cmd"].as_str().unwrap_or("");
    Some(match r["event"].as_str()? {
        "reply" => {
            // A newer local write can land while the old request is in flight.
            let sent = r["sent"].as_str();
            let same = sent.is_some() && sent == pending;
            let ok = r["ok"] == true;
            let ack = sent.is_some() && sent == r["remoteOp"].as_str();
            if !ok && r["revision"] == r["known"] {
                json!({"unchanged":true})
            } else if ok || ack {
                json!({"clear":same})
            } else if pending.is_some() {
                json!({"conflict":true})
            } else {
                json!({"replace":true})
            }
        }
        "command" => {
            let idle = cmd.is_empty() && pending.is_none() && r["elapsed"].as_f64()? > 60000.;
            let changed = !matches!(cmd, "" | "pair" | "remote" | "sync" | "practice");
            let stale = changed
                && cmd != "local"
                && r.get("revision").is_some()
                && r["revision"] != r["known"];
            json!({"cancel":stale,"upload":linked&&!conflict&&(idle||changed),"poll":!cmd.is_empty()||idle})
        }
        "status" => {
            let status = if conflict {
                "Xung đột"
            } else if !linked {
                "Trên máy"
            } else if r["offline"] == true {
                "Mất kết nối"
            } else if pending.is_some() {
                "Chờ gửi"
            } else {
                "Đã đồng bộ"
            };
            json!({"linked":linked,"conflict":conflict,"status":status})
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_ack_preserves_newer_play() {
        for ok in [false, true] {
            let reply=decide(&json!({"event":"reply","sent":"old","pending":"new","ok":ok,"remoteOp":"old","revision":3,"known":2})).unwrap();
            assert_eq!(reply, json!({"clear":false}));
        }
    }
    #[test]
    fn concurrent_write_conflicts_and_stale_tap_cancels() {
        assert_eq!(decide(&json!({"event":"reply","sent":"a","pending":"b","remoteOp":"other","revision":2,"known":1})).unwrap()["conflict"],true);
        assert_eq!(
            decide(&json!({"event":"command","elapsed":0,"cmd":"up","revision":1,"known":2}))
                .unwrap()["cancel"],
            true
        );
    }
}
