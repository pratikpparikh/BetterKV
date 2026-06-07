use crate::util::{Args, eq_ascii, parse_i64_bytes, parse_u64_bytes, wrong_args};
use protocol::types::{BulkData, RespFrame};
use engine::store::Store;
use std::sync::OnceLock;
use std::time::Instant;

pub(crate) fn auth(args: &Args) -> RespFrame {
    if args.len() != 2 && args.len() != 3 {
        return wrong_args("AUTH");
    }
    RespFrame::ok()
}

pub(crate) fn hello(args: &Args) -> RespFrame {
    if args.len() == 1 {
        return hello_response(2);
    }

    let Some(version) = parse_u64_bytes(&args[1]) else {
        return RespFrame::error_static("ERR Protocol version is not an integer or out of range");
    };

    match version {
        2 | 3 => hello_response(version as u8),
        _ => RespFrame::error_static("NOPROTO unsupported protocol version"),
    }
}

fn hello_response(proto: u8) -> RespFrame {
    if proto == 3 {
        return RespFrame::Map(vec![
            (
                RespFrame::Bulk(Some(BulkData::from_vec(b"server".to_vec()))),
                RespFrame::Bulk(Some(BulkData::from_vec(b"betterkv".to_vec()))),
            ),
            (
                RespFrame::Bulk(Some(BulkData::from_vec(b"version".to_vec()))),
                RespFrame::Bulk(Some(BulkData::from_vec(
                    env!("CARGO_PKG_VERSION").as_bytes().to_vec(),
                ))),
            ),
            (
                RespFrame::Bulk(Some(BulkData::from_vec(b"proto".to_vec()))),
                RespFrame::Integer(3),
            ),
            (
                RespFrame::Bulk(Some(BulkData::from_vec(b"id".to_vec()))),
                RespFrame::Integer(1),
            ),
            (
                RespFrame::Bulk(Some(BulkData::from_vec(b"mode".to_vec()))),
                RespFrame::Bulk(Some(BulkData::from_vec(b"standalone".to_vec()))),
            ),
            (
                RespFrame::Bulk(Some(BulkData::from_vec(b"role".to_vec()))),
                RespFrame::Bulk(Some(BulkData::from_vec(b"master".to_vec()))),
            ),
            (
                RespFrame::Bulk(Some(BulkData::from_vec(b"modules".to_vec()))),
                RespFrame::Array(Some(vec![])),
            ),
        ]);
    }

    RespFrame::Array(Some(vec![
        RespFrame::Bulk(Some(BulkData::from_vec(b"server".to_vec()))),
        RespFrame::Bulk(Some(BulkData::from_vec(b"betterkv".to_vec()))),
        RespFrame::Bulk(Some(BulkData::from_vec(b"version".to_vec()))),
        RespFrame::Bulk(Some(BulkData::from_vec(
            env!("CARGO_PKG_VERSION").as_bytes().to_vec(),
        ))),
        RespFrame::Bulk(Some(BulkData::from_vec(b"proto".to_vec()))),
        RespFrame::Integer(proto as i64),
        RespFrame::Bulk(Some(BulkData::from_vec(b"id".to_vec()))),
        RespFrame::Integer(1),
        RespFrame::Bulk(Some(BulkData::from_vec(b"mode".to_vec()))),
        RespFrame::Bulk(Some(BulkData::from_vec(b"standalone".to_vec()))),
        RespFrame::Bulk(Some(BulkData::from_vec(b"role".to_vec()))),
        RespFrame::Bulk(Some(BulkData::from_vec(b"master".to_vec()))),
        RespFrame::Bulk(Some(BulkData::from_vec(b"modules".to_vec()))),
        RespFrame::Array(Some(vec![])),
    ]))
}

pub(crate) fn client(args: &Args) -> RespFrame {
    if args.len() < 2 {
        return wrong_args("CLIENT");
    }

    let sub = args[1].as_slice();
    if eq_ascii(sub, b"SETINFO") || eq_ascii(sub, b"SETNAME") {
        RespFrame::ok()
    } else if eq_ascii(sub, b"GETNAME") {
        RespFrame::Bulk(None)
    } else if eq_ascii(sub, b"ID") {
        RespFrame::Integer(1)
    } else {
        RespFrame::error_static("ERR unknown subcommand for CLIENT")
    }
}

pub(crate) fn select_db(args: &Args) -> RespFrame {
    if args.len() != 2 {
        return wrong_args("SELECT");
    }

    match parse_i64_bytes(&args[1]) {
        Some(index) if (0..=15).contains(&index) => RespFrame::ok(),
        Some(_) => RespFrame::error_static("ERR DB index is out of range"),
        None => RespFrame::error_static("ERR value is not an integer or out of range"),
    }
}

pub(crate) fn quit(_args: &Args) -> RespFrame {
    RespFrame::ok()
}

pub(crate) fn ping(args: &Args) -> RespFrame {
    if args.len() == 1 {
        return RespFrame::simple_static("PONG");
    }
    if args.len() == 2 {
        return RespFrame::Bulk(Some(BulkData::Arg(args[1].clone())));
    }
    wrong_args("PING")
}

pub(crate) fn echo(args: &Args) -> RespFrame {
    if args.len() != 2 {
        return wrong_args("ECHO");
    }
    RespFrame::Bulk(Some(BulkData::Arg(args[1].clone())))
}


fn server_start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

pub(crate) fn info(store: &Store, _args: &Args) -> RespFrame {
    // INFO and `INFO <section>` are both accepted; all sections are returned
    // (clients tolerate extra sections). Section filtering can be added later.
    let uptime = server_start().elapsed().as_secs();
    let dbsize = store.dbsize();
    let mut body = String::new();
    body.push_str("# Server\r\n");
    body.push_str("redis_version:7.2.0\r\n");
    body.push_str("redis_mode:standalone\r\n");
    body.push_str("run_id:0000000000000000000000000000000000000000\r\n");
    body.push_str("tcp_port:6379\r\n");
    body.push_str(&format!("uptime_in_seconds:{}\r\n", uptime));
    body.push_str("# Clients\r\n");
    body.push_str("connected_clients:1\r\n");
    body.push_str("blocked_clients:0\r\n");
    body.push_str("# Memory\r\n");
    body.push_str("used_memory:1048576\r\n");
    body.push_str("maxmemory:0\r\n");
    body.push_str("maxmemory_policy:noeviction\r\n");
    body.push_str("# Persistence\r\n");
    body.push_str("loading:0\r\n");
    body.push_str("rdb_bgsave_in_progress:0\r\n");
    body.push_str("aof_enabled:1\r\n");
    body.push_str("# Stats\r\n");
    body.push_str("total_connections_received:1\r\n");
    body.push_str("total_commands_processed:1\r\n");
    body.push_str("instantaneous_ops_per_sec:0\r\n");
    body.push_str("# Replication\r\n");
    body.push_str("role:master\r\n");
    body.push_str("connected_slaves:0\r\n");
    body.push_str("# Keyspace\r\n");
    if dbsize > 0 {
        body.push_str(&format!("db0:keys={},expires=0,avg_ttl=0\r\n", dbsize));
    }
    RespFrame::Bulk(Some(BulkData::from_vec(body.into_bytes())))
}
