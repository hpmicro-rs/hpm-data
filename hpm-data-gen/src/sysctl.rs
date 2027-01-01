//! parse sysctl registers from sdk_code

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::LazyLock,
};

// Defined in hpm_sysctl_drv.h
// This is the relation between the resource and the group link number.
// The conversion logic is `sysctl_enable_group_resource`.
const SYSCTL_RESOURCE_LINKABLE_START: u32 = 256;

static HPM_SDK_BASE: LazyLock<PathBuf> = LazyLock::new(|| {
    std::env::var("HPM_SDK_BASE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap().join("./hpm_sdk"))
});

static HPM5300_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM5300",
        HPM_SDK_BASE.join("soc/HPM5300/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM5300 sysctl info")
});
static HPM5E00_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM5E00",
        HPM_SDK_BASE.join("soc/HPM5E00/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM5E00 sysctl info")
});
static HPM6200_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM6200",
        HPM_SDK_BASE.join("soc/HPM6200/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM6200 sysctl info")
});
static HPM6300_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM6300",
        HPM_SDK_BASE.join("soc/HPM6300/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM6300 sysctl info")
});
static HPM6700_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM6700",
        HPM_SDK_BASE.join("soc/HPM6700/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM6700 sysctl info")
});
static HPM6800_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM6800",
        HPM_SDK_BASE.join("soc/HPM6800/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM6800 sysctl info")
});
static HPM6E00_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM6E00",
        HPM_SDK_BASE.join("soc/HPM6E00/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM6E00 sysctl info")
});
static HPM6P00_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM6P00",
        HPM_SDK_BASE.join("soc/HPM6P00/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM6P00 sysctl info")
});
static HPM5100_SYSCTL: LazyLock<SysctlInfo> = LazyLock::new(|| {
    load_sysctl_info_from_header(
        "HPM5100",
        HPM_SDK_BASE.join("soc/HPM5100/ip/hpm_sysctl_regs.h"),
    )
    .expect("Failed to load HPM5100 sysctl info")
});

/// Normalize HPM6700 SDK names to 4-char format for consistency with other series.
/// HPM6700 is the earliest chip in the HPMicro series, so its SDK uses full names.
fn normalize_hpm67_sdk_name(name: &str) -> String {
    let mut name = name
        .replace("GPTMR", "TMR")
        .replace("UART", "URT")
        .replace("MCHTMR", "MCT")
        .replace("NTMR", "NTM")
        .replace("SDXC", "SDC")
        .replace("ENET", "ETH");

    // Handle special cases without number suffix
    name = match name.as_str() {
        "HDMA" => "DMA0".to_string(),
        "XDMA" => "DMA1".to_string(),
        "SDP" => "SDP0".to_string(),
        "RNG" => "RNG0".to_string(),
        "KEYM" => "KMAN".to_string(),
        "PDM" => "PDM0".to_string(),
        "ROM" => "ROM0".to_string(),
        _ => name,
    };

    name
}

#[derive(Debug, Clone)]
pub struct SysctlInfo {
    #[allow(dead_code)]
    pub chip_family: String,
    // for resources register
    pub resources: HashMap<String, u32>,
    // For clocks register
    pub clocks: HashMap<String, u32>,
}

impl SysctlInfo {
    // SDK name is 4 char name, like MCT0, CAN0, TMR0, etc.
    // Here, we need to convert peripheral name to SDK name for lookup.
    fn peripheral_name_to_sdk_name(&self, name: &str) -> String {
        // Chips that expose several DMA instances name them HDMA0/HDMA1 (HPM5100),
        // and their SYSCTL_RESOURCE_* macros are HDMA0/HDMA1 too. The rewrite below
        // (HDMA -> DMA0) would turn them into "DMA00"/"DMA01" and never match.
        if let Some(rest) = name.strip_prefix("HDMA") {
            if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
                return name.to_string();
            }
        }

        let trans: &[(&str, &str)] = &[
            ("MCHTMR", "MCT"),
            ("GPTMR", "TMR"),
            ("OPAMP", "OPA"),
            ("UART", "URT"),
            ("KEYM", "KMAN"),
            ("CRC", "CRC0"),
            ("FFA", "FFA0"),
            ("MBX0A", "MBX0"),
            ("MBX0B", "MBX0"),
            ("MBX1A", "MBX1"),
            ("MBX1B", "MBX1"),
            ("SDP", "SDP0"),
            ("NTMR", "NTM"),
            ("SDXC", "SDC"),
            ("ENET", "ETH"),
            ("PPI", "PPI0"),
            ("SEI", "SEI0"),
            ("RNG", "RNG0"),
            ("TSW", "TSW0"),
            ("PLB", "PLB0"),
            ("PDM", "PDM0"),
            // HPM53/HPM62/HPM68/HPM6E use MCAN -> CAN
            ("MCAN", "CAN"),
            // HPM63/HPM67 use HDMA/XDMA -> DMA0/DMA1
            ("HDMA", "DMA0"),
            ("XDMA", "DMA1"),
        ];

        let mut pname = name.to_string();
        for (k, v) in trans {
            if pname.starts_with(*k) {
                pname = pname.replace(k, v);
                break;
            }
        }

        pname
    }

    /// Candidate SDK names for a peripheral: the name itself first, then the
    /// legacy 4-char rewrite. Some families keep HDMA/XDMA/MCAN in their
    /// SYSCTL headers while HPM6300/HPM6700 renamed them (DMA0/CAN0), so try both.
    fn name_candidates(&self, name: &str) -> Vec<String> {
        let mut out = vec![name.to_string()];
        let alt = self.peripheral_name_to_sdk_name(name);
        if alt != name {
            out.push(alt);
        }
        out
    }

    fn get_resource(&self, name: &str) -> Option<u32> {
        self.name_candidates(name)
            .iter()
            .find_map(|n| self.resources.get(n).copied())
    }

    fn get_clock(&self, name: &str) -> Option<u32> {
        self.name_candidates(name)
            .iter()
            .find_map(|n| self.clocks.get(n).copied())
    }

    fn get_clock_top_resource(&self, name: &str) -> Option<u32> {
        self.name_candidates(name).iter().find_map(|n| {
            self.resources
                .get(&format!("CLK_TOP_{}", n))
                .copied()
        })
    }
}

fn load_sysctl_info_from_header<P: AsRef<Path>>(
    chip_family: &str,
    header_path: P,
) -> anyhow::Result<SysctlInfo> {
    let content = std::fs::read_to_string(&header_path)
        .expect(format!("Failed to read file: {:?}", header_path.as_ref().display()).as_str());

    let is_hpm67 = chip_family.starts_with("HPM67") || chip_family.starts_with("HPM64");

    // #define SYSCTL_RESOURCE_MCT0 (258UL)
    // => MCT0: 258
    let resource_pattern =
        regex::Regex::new(r"#define\s+SYSCTL_RESOURCE_(\w+)\s+\((\d+)UL\)").expect("Invalid regex");
    let resources: HashMap<String, u32> = resource_pattern
        .captures_iter(&content)
        .map(|cap| {
            let mut name = cap.get(1).unwrap().as_str().to_string();
            if is_hpm67 {
                name = normalize_hpm67_sdk_name(&name);
            }
            (name, cap.get(2).unwrap().as_str().parse().unwrap())
        })
        .collect();

    // #define SYSCTL_CLOCK_CLK_TOP_TMR2 (11UL)
    // => TMR2: 11
    let clock_top_pattern =
        regex::Regex::new(r"#define\s+SYSCTL_CLOCK_CLK_TOP_(\w+)\s+\((\d+)UL\)")
            .expect("Invalid regex");
    let mut clocks: HashMap<String, u32> = clock_top_pattern
        .captures_iter(&content)
        .map(|cap| {
            let mut name = cap.get(1).unwrap().as_str().to_string();
            if is_hpm67 {
                name = normalize_hpm67_sdk_name(&name);
            }
            (name, cap.get(2).unwrap().as_str().parse().unwrap())
        })
        .collect();

    // Fix: HPM67 has single `MCHTMR` clock which is actually for core1 (MCHTMR1)
    // After normalization, it becomes `MCT`, we rename it to `MCT1`
    if is_hpm67 {
        if let Some(i) = clocks.remove("MCT") {
            clocks.insert("MCT1".to_string(), i);
        }
    }

    println!(
        "    Load SYSCTL for {}: {} resources, {} clocks",
        chip_family,
        resources.len(),
        clocks.len()
    );

    Ok(SysctlInfo {
        chip_family: chip_family.to_string(),
        resources,
        clocks,
    })
}

pub fn add_sysctl_from_sdk<P: AsRef<Path>>(
    _data_dir: P,
    chip: &mut hpm_data_serde::Chip,
) -> anyhow::Result<()> {
    let chip_name = &chip.name;

    let info = match chip_name {
        n if n.starts_with("HPM53") => &HPM5300_SYSCTL,
        n if n.starts_with("HPM51") => &HPM5100_SYSCTL,
        n if n.starts_with("HPM5E") => &HPM5E00_SYSCTL,
        n if n.starts_with("HPM62") => &HPM6200_SYSCTL,
        n if n.starts_with("HPM63") => &HPM6300_SYSCTL,
        n if n.starts_with("HPM67") || n.starts_with("HPM64") => &HPM6700_SYSCTL,
        n if n.starts_with("HPM68") => &HPM6800_SYSCTL,
        n if n.starts_with("HPM6E") => &HPM6E00_SYSCTL,
        n if n.starts_with("HPM6P") => &HPM6P00_SYSCTL,
        _ => anyhow::bail!(
            "Unknown chip: {} - please add mapping in sysctl.rs",
            chip_name
        ),
    };

    // build Systick info
    // only one core variant
    let core = &mut chip.cores[0];

    core.resources = info
        .resources
        .iter()
        .map(|(name, idx)| hpm_data_serde::chip::core::Resource {
            name: name.clone(),
            index: *idx as _,
        })
        .collect();
    core.resources.sort_by_key(|r| r.index);
    core.clocks = info
        .clocks
        .iter()
        .map(|(name, idx)| hpm_data_serde::chip::core::Clock {
            name: name.clone(),
            index: *idx as _,
        })
        .collect();
    core.clocks.sort_by_key(|r| r.index);

    // match clocks and resources to peripherals
    for periph in &mut core.peripherals {
        if periph.sysctl.is_some() {
            continue; // already set
        }

        let res = info.get_resource(&periph.name);

        let Some(res_no) = res else {
            continue; // skip peripherals without sysctl
        };

        let clock = info.get_clock(&periph.name);

        let clock_top_res_no = info.get_clock_top_resource(&periph.name);

        if res_no < SYSCTL_RESOURCE_LINKABLE_START {
            continue; // skip non-linkable resources
        }

        let link_index = (res_no - SYSCTL_RESOURCE_LINKABLE_START) / 32;
        let link_offset = (res_no - SYSCTL_RESOURCE_LINKABLE_START) % 32;

        let sysclk = hpm_data_serde::chip::core::peripheral::Sysctl {
            group_link: link_index as _,
            group_bit_offset: link_offset as _,
            resource: res_no as _,
            resource_clock_top: clock_top_res_no.map(|c| c as usize),
            clock_node: clock.map(|c| c as usize),
        };

        periph.sysctl = Some(sysclk);
    }

    Ok(())
}
