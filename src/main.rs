#![forbid(unsafe_code)]
//! SigmaOS-ac — process accounting and billing CLI.
//!
//! Commands:
//!   start <pid> <comm> <uid> <gid> [args...]
//!   update <pid> <cpu> <mem> <disk> <net>
//!   end <pid> [exit-status]
//!   list [--user UID] [--comm NAME]
//!   top [--cpu|--mem] [N]
//!   billing
//!   stats
//!
//! State: `--file PATH`, `$SIGMAOS_AC_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/acct.json`.

use sigmaos_ac::AccountingManager;
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-ac: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-ac [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 start <pid> <comm> <uid> <gid> [args...]\n\
         \x20 update <pid> <cpu> <mem> <disk> <net>\n\
         \x20 end <pid> [exit-status]\n\
         \x20 list [--user UID] [--comm NAME]\n\
         \x20 top [--cpu|--mem] [N]\n\
         \x20 billing\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn state_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_AC_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/acct.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/acct.json"))
        })
        .unwrap_or_else(|| PathBuf::from("acct.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn parse_u32(s: &str, what: &str) -> Result<u32, ExitCode> {
    s.parse::<u32>()
        .map_err(|_| fail(format!("invalid {what}: {s}")))
}

fn parse_u64(s: &str, what: &str) -> Result<u64, ExitCode> {
    s.parse::<u64>()
        .map_err(|_| fail(format!("invalid {what}: {s}")))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match state_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some((cmd, cmd_args)) = rest.split_first() else {
        usage();
    };
    let mut mgr = match AccountingManager::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let mut dirty = false;

    let code = match cmd.as_str() {
        "start" => {
            let (Some(pid), Some(comm), Some(uid), Some(gid)) = (
                cmd_args.first(),
                cmd_args.get(1),
                cmd_args.get(2),
                cmd_args.get(3),
            ) else {
                return fail("usage: start <pid> <comm> <uid> <gid> [args...]");
            };
            let pid = match parse_u32(pid, "pid") {
                Ok(v) => v,
                Err(c) => return c,
            };
            let uid = match parse_u32(uid, "uid") {
                Ok(v) => v,
                Err(c) => return c,
            };
            let gid = match parse_u32(gid, "gid") {
                Ok(v) => v,
                Err(c) => return c,
            };
            let args: Vec<String> = cmd_args.get(4..).unwrap_or(&[]).to_vec();
            if mgr.start_process(pid, comm.clone(), uid, gid, args, String::new()) {
                dirty = true;
                ExitCode::SUCCESS
            } else {
                fail(format!("cannot start pid {pid} (already running?)"))
            }
        }
        "update" => {
            let (Some(pid), Some(cpu), Some(mem), Some(disk), Some(net)) = (
                cmd_args.first(),
                cmd_args.get(1),
                cmd_args.get(2),
                cmd_args.get(3),
                cmd_args.get(4),
            ) else {
                return fail("usage: update <pid> <cpu> <mem> <disk> <net>");
            };
            let pid = match parse_u32(pid, "pid") {
                Ok(v) => v,
                Err(c) => return c,
            };
            let vals = [cpu, mem, disk, net];
            let mut nums = [0u64; 4];
            for (i, v) in vals.iter().enumerate() {
                match parse_u64(v, "counter") {
                    Ok(n) => nums[i] = n,
                    Err(c) => return c,
                }
            }
            if mgr.update_process(pid, nums[0], nums[1], nums[2], nums[3]) {
                dirty = true;
                ExitCode::SUCCESS
            } else {
                fail(format!("no such process: {pid}"))
            }
        }
        "end" => {
            let (Some(pid), status) = (cmd_args.first(), cmd_args.get(1)) else {
                usage()
            };
            let pid = match parse_u32(pid, "pid") {
                Ok(v) => v,
                Err(c) => return c,
            };
            let status = match status {
                Some(s) => match s.parse::<i32>() {
                    Ok(v) => v,
                    Err(_) => return fail(format!("invalid exit status: {s}")),
                },
                None => 0,
            };
            if mgr.end_process(pid, status) {
                dirty = true;
                ExitCode::SUCCESS
            } else {
                fail(format!("no such process: {pid}"))
            }
        }
        "list" => {
            let mut user: Option<u32> = None;
            let mut comm: Option<&str> = None;
            let mut it = cmd_args.iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--user" => match it.next().and_then(|v| v.parse::<u32>().ok()) {
                        Some(v) => user = Some(v),
                        None => return fail("--user requires a uid"),
                    },
                    "--comm" => match it.next() {
                        Some(v) => comm = Some(v.as_str()),
                        None => return fail("--comm requires a name"),
                    },
                    _ => return fail(format!("unknown option: {a}")),
                }
            }
            let procs: Vec<_> = mgr
                .get_all_processes()
                .into_iter()
                .filter(|p| user.is_none_or(|u| p.uid == u))
                .filter(|p| comm.is_none_or(|c| p.comm == c))
                .collect();
            for p in procs {
                println!(
                    "{:>6} {:<16} uid:{:<6} cpu:{:<8} mem:{:<10} exit:{}",
                    p.pid, p.comm, p.uid, p.cpu_time, p.memory_usage, p.exit_status
                );
            }
            ExitCode::SUCCESS
        }
        "top" => {
            let mut by_mem = false;
            let mut limit = 10usize;
            for a in cmd_args {
                match a.as_str() {
                    "--cpu" => by_mem = false,
                    "--mem" => by_mem = true,
                    _ => match a.parse::<usize>() {
                        Ok(v) if v > 0 => limit = v,
                        _ => return fail(format!("invalid argument: {a}")),
                    },
                }
            }
            let ranked = if by_mem {
                mgr.get_top_processes_by_memory(limit)
            } else {
                mgr.get_top_processes_by_cpu(limit)
            };
            for p in ranked {
                println!(
                    "{:>6} {:<16} uid:{:<6} cpu:{:<8} mem:{:<10}",
                    p.pid, p.comm, p.uid, p.cpu_time, p.memory_usage
                );
            }
            ExitCode::SUCCESS
        }
        "billing" => {
            let report = mgr.generate_billing_report();
            println!("processes: {}", report.total_processes);
            println!("cpu-seconds: {}", report.total_cpu_time);
            println!("billing units: {:.4}", report.total_billing_units);
            println!("rate: {:.6}/cpu-sec", report.billing_rate);
            for (uid, amount) in &report.user_billing {
                println!("user {uid}: {amount:.4}");
            }
            ExitCode::SUCCESS
        }
        "stats" => {
            let st = mgr.get_statistics();
            println!("processes: {}", st.total_processes);
            println!("cpu-time: {}", st.total_cpu_time);
            println!("mem-total: {}", st.total_memory_usage);
            println!("disk-io: {}", st.total_disk_io);
            println!("net-io: {}", st.total_network_io);
            println!("billing: {:.4}", st.total_billing_units);
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    code
}
