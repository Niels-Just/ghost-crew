//! Processor, memory, network and the busiest programs, straight from the kernel. No helper programs are started.
//! Every processor figure is a share of the whole computer, so the programs in the list add up to the total.

use std::{
    collections::HashMap,
    ffi::CStr,
    mem::{size_of, zeroed},
    rc::Rc,
    time::Instant,
};

/// Interface counters are 32-bit and wrap, so subtract with wrap-around.
fn delta(new: u32, old: u32) -> f64 {
    new.wrapping_sub(old) as f64
}

/// A program with everything it runs: browsers and the like split themselves into dozens of processes.
#[derive(Clone, Debug, PartialEq)]
pub struct Proc {
    pub name: String,
    /// Share of all cores together, 0..1.
    pub cpu: f64,
    /// Bytes; 0 when macOS does not tell.
    pub mem: f64,
}

/// Every reading is the difference with the one before it, so the previous counters are kept here.
pub struct Stats {
    host: libc::mach_port_t,
    /// (busy, total) processor time at the last `cpu` and `busiest` calls.
    ticks: Option<(u64, u64)>,
    procs_ticks: Option<(u64, u64)>,
    /// Bytes (in, out) of each network port.
    net: HashMap<String, (u32, u32)>,
    net_at: Option<Instant>,
    /// Processor time used by each process, and the program it belongs to.
    procs: HashMap<i32, (u64, Rc<str>)>,
    procs_at: Option<Instant>,
    ns_per_tick: f64,
}

impl Stats {
    #[allow(deprecated)]
    pub fn new() -> Self {
        let mut tb: libc::mach_timebase_info = unsafe { zeroed() };
        unsafe { libc::mach_timebase_info(&mut tb) };
        Stats {
            host: unsafe { libc::mach_host_self() },
            ticks: None,
            procs_ticks: None,
            net: HashMap::new(),
            net_at: None,
            procs: HashMap::new(),
            procs_at: None,
            ns_per_tick: tb.numer as f64 / tb.denom.max(1) as f64,
        }
    }

    /// Processor time counted by the kernel since start-up: (busy, total), over all cores.
    fn load(&self) -> Option<(u64, u64)> {
        let mut i: libc::host_cpu_load_info = unsafe { zeroed() };
        let mut n = (size_of::<libc::host_cpu_load_info>() / size_of::<libc::integer_t>()) as u32;
        if unsafe {
            libc::host_statistics64(self.host, libc::HOST_CPU_LOAD_INFO, &mut i as *mut _ as *mut _, &mut n)
        } != 0
        {
            return None;
        }
        let t = i.cpu_ticks;
        let busy = t[0] as u64 + t[1] as u64 + t[3] as u64;
        Some((busy, busy + t[2] as u64)) // user, system, idle, nice
    }

    /// Share of all cores in use since the last call, 0..1.
    pub fn cpu(&mut self) -> Option<f64> {
        let now = self.load()?;
        let old = self.ticks.replace(now)?;
        share(now, old)
    }

    /// App memory + wired + compressed, as Activity Monitor counts it.
    pub fn memory(&self) -> f64 {
        let mut v: libc::vm_statistics64 = unsafe { zeroed() };
        let mut n = (size_of::<libc::vm_statistics64>() / size_of::<libc::integer_t>()) as u32;
        if unsafe {
            libc::host_statistics64(self.host, libc::HOST_VM_INFO64, &mut v as *mut _ as *mut _, &mut n)
        } != 0
        {
            return 0.0;
        }
        let pages = v.internal_page_count as f64 - v.purgeable_count as f64
            + v.wire_count as f64
            + v.compressor_page_count as f64;
        pages * unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as f64
    }

    /// Memory in this computer, in bytes.
    pub fn physical() -> f64 {
        let (mut v, mut n) = (0u64, 8usize);
        unsafe {
            libc::sysctlbyname(
                c"hw.memsize".as_ptr(),
                &mut v as *mut _ as *mut _,
                &mut n,
                std::ptr::null_mut(),
                0,
            )
        };
        v.max(1) as f64
    }

    /// Bytes per second (down, up) over the Wi-Fi and Ethernet ports.
    pub fn network(&mut self) -> (f64, f64) {
        let mut now = HashMap::new();
        let mut list = std::ptr::null_mut();
        unsafe {
            if libc::getifaddrs(&mut list) != 0 {
                return (0.0, 0.0);
            }
            let mut p = list;
            while !p.is_null() {
                let i = &*p;
                p = i.ifa_next;
                if i.ifa_addr.is_null()
                    || i.ifa_data.is_null()
                    || (*i.ifa_addr).sa_family as i32 != libc::AF_LINK
                {
                    continue;
                }
                let name = CStr::from_ptr(i.ifa_name).to_string_lossy();
                if name.starts_with("en") {
                    let d = &*(i.ifa_data as *const libc::if_data);
                    now.insert(name.into_owned(), (d.ifi_ibytes, d.ifi_obytes));
                }
            }
            libc::freeifaddrs(list);
        }
        let secs = self.net_at.replace(Instant::now()).map(|t| t.elapsed().as_secs_f64());
        let mut speed = (0.0, 0.0);
        if let Some(secs) = secs.filter(|s| *s > 0.05) {
            for (name, new) in &now {
                if let Some(old) = self.net.get(name) {
                    speed.0 += delta(new.0, old.0) / secs;
                    speed.1 += delta(new.1, old.1) / secs
                }
            }
        }
        self.net = now;
        speed
    }

    /// The user's busiest programs, and one line for everything else: macOS hides the figures of its own processes from
    /// ordinary programs, but not their total.
    pub fn busiest(&mut self, count: usize) -> Vec<Proc> {
        let mut pids = vec![0i32; 4096];
        let bytes = unsafe {
            libc::proc_listpids(
                4, /* PROC_UID_ONLY */
                libc::getuid(),
                pids.as_mut_ptr() as *mut _,
                (pids.len() * 4) as i32,
            )
        };
        pids.truncate(bytes.max(0) as usize / 4);
        let cores = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) }.max(1) as f64;
        // processor time there was to use since the last call, in the kernel's own unit
        let there_was = self
            .procs_at
            .replace(Instant::now())
            .map(|t| t.elapsed().as_nanos() as f64 / self.ns_per_tick * cores);
        let mut now = HashMap::with_capacity(pids.len());
        let mut used_by: HashMap<Rc<str>, (f64, Vec<i32>)> = HashMap::new();
        for pid in pids.into_iter().filter(|p| *p > 0) {
            let mut t: libc::proc_taskinfo = unsafe { zeroed() };
            let n = size_of::<libc::proc_taskinfo>() as i32;
            if unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTASKINFO, 0, &mut t as *mut _ as *mut _, n) }
                != n
            {
                continue;
            }
            let used = t.pti_total_user + t.pti_total_system;
            // a lower count means that the number has passed to a new process
            let old = self.procs.get(&pid).filter(|old| old.0 <= used);
            let name = old.map_or_else(|| program(pid).into(), |old| old.1.clone());
            let program = used_by.entry(name.clone()).or_default();
            program.1.push(pid);
            if let (Some(there_was), Some(old)) = (there_was, old) {
                program.0 += (used - old.0) as f64 / there_was
            }
            now.insert(pid, (used, name));
        }
        self.procs = now;
        let mine: f64 = used_by.values().map(|p| p.0).sum();
        let all = self.load().and_then(|now| self.procs_ticks.replace(now).and_then(|old| share(now, old)));
        let mut top: Vec<_> = used_by.into_iter().collect();
        top.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
        top.truncate(count.saturating_sub(1));
        let mut list: Vec<Proc> = top
            .into_iter()
            .map(|(name, (cpu, pids))| Proc {
                name: name.to_string(),
                cpu,
                mem: pids.into_iter().map(footprint).sum(),
            })
            .collect();
        if let Some(all) = all {
            list.push(Proc { name: "macOS itself".into(), cpu: (all - mine).max(0.0), mem: 0.0 });
            list.sort_by(|a, b| b.cpu.total_cmp(&a.cpu))
        }
        list
    }
}

/// The program a process belongs to: the app whose folder it lies in, or else its own name.
fn program(pid: i32) -> String {
    let mut b = [0u8; 4096];
    let n = unsafe { libc::proc_pidpath(pid, b.as_mut_ptr() as *mut _, b.len() as u32) }.max(0) as usize;
    if let Some(app) = app_in(&String::from_utf8_lossy(&b[..n])) {
        return app.into();
    }
    let n = unsafe { libc::proc_name(pid, b.as_mut_ptr() as *mut _, 256) }.max(0) as usize;
    String::from_utf8_lossy(&b[..n]).into_owned()
}

/// The outermost app in a path: helpers lie in apps of their own, inside the one they work for.
fn app_in(path: &str) -> Option<&str> {
    path.split('/').find_map(|folder| folder.strip_suffix(".app"))
}

/// Memory a process is charged for, the same figure as Activity Monitor's Memory column.
fn footprint(pid: i32) -> f64 {
    unsafe {
        let mut r: libc::rusage_info_v2 = zeroed();
        if libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, &mut r as *mut _ as *mut _) == 0 {
            r.ri_phys_footprint as f64
        } else {
            0.0
        }
    }
}

/// Busy share of the time between two counts.
fn share(now: (u64, u64), old: (u64, u64)) -> Option<f64> {
    (now.1 > old.1 && now.0 >= old.0).then(|| (now.0 - old.0) as f64 / (now.1 - old.1) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counters_wrap() {
        assert_eq!(delta(5, u32::MAX - 4), 10.0)
    }

    #[test]
    fn helpers_belong_to_their_app() {
        let helper =
            "/Applications/Google Chrome.app/Contents/Helpers/Google Chrome Helper.app/Contents/MacOS/x";
        assert_eq!(app_in(helper), Some("Google Chrome"));
        assert_eq!(app_in("/usr/local/bin/node"), None)
    }

    #[test]
    fn live_readings_make_sense() {
        let mut s = Stats::new();
        s.cpu();
        s.busiest(3);
        let t = Instant::now();
        let mut x = 0u64;
        while t.elapsed().as_millis() < 2100 {
            // the kernel refreshes its counters only once a second
            x = std::hint::black_box(x + 1)
        }
        let c = s.cpu().unwrap();
        assert!(c > 0.0 && c <= 1.0);
        let m = s.memory() / Stats::physical();
        assert!(m > 0.05 && m < 1.2, "{m}");
        // this test keeps one core busy
        let cores = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) } as f64;
        let list = s.busiest(4000);
        let me =
            list.iter().filter(|p| p.name.starts_with("crew")).map(|p| p.cpu).fold(0.0, f64::max) * cores;
        assert!(me > 0.6 && me < 1.4, "own busy loop read as {me} cores");
        let sum: f64 = list.iter().map(|p| p.cpu).sum();
        assert!(sum <= 1.05, "the list adds up to {sum}");
    }
}
