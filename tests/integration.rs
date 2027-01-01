//! End-to-end TDD integration tests for xmrs (run in CI/CD).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use xmrs::algorithm::AlgorithmId;
use xmrs::arch::{BitWidth, CpuArch, CpuCategory, CpuProfile, IsaClass};
use xmrs::api::{ApiMetrics, ApiServer};
use xmrs::bench::{run_benchmark, run_benchmark_with_limit};
use xmrs::config::{Config, PoolConfig};
use xmrs::crypto::aes::aes128_encrypt_block;
use xmrs::crypto::blake2b::blake2b_256;
use xmrs::crypto::keccak::keccak256;
use xmrs::crypto::micro::micro_pow_hash;
use xmrs::gpu::{GpuBackend, GpuModel, GpuTier};
use xmrs::job::encode_hex;
use xmrs::stratum::StratumClient;
use xmrs::worker::WorkerPool;

#[test]
fn tdd_crypto_vectors_end_to_end() {
    assert_eq!(
        encode_hex(&keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
    assert_eq!(
        encode_hex(&blake2b_256(b"abc")),
        "bddd813c634239723171ef3fee98579b94964e3bb1cb3e427262c8c068d52319"
    );
    let key = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let pt = [
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff,
    ];
    assert_eq!(
        encode_hex(&aes128_encrypt_block(&pt, &key)),
        "69c4e0d86a7b0430d8cdb78070b4c55a"
    );
}

#[test]
fn tdd_mock_stratum_login_mine_and_submit() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();

    let server = thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(sock.try_clone().unwrap());

        let mut login_req = String::new();
        reader.read_line(&mut login_req).unwrap();
        assert!(login_req.contains("\"method\":\"login\""));

        let blob = "07".repeat(76);
        let login_resp = format!(
            r#"{{"id":1,"jsonrpc":"2.0","error":null,"result":{{"id":"c1","job":{{"job_id":"j99","blob":"{}","target":"ffffff7f","algo":"cn-pico"}}}}}}"#,
            blob
        );
        writeln!(sock, "{}", login_resp).unwrap();
        sock.flush().unwrap();

        let mut submit_req = String::new();
        reader.read_line(&mut submit_req).unwrap();
        assert!(submit_req.contains("\"method\":\"submit\""));
        assert!(submit_req.contains("\"job_id\":\"j99\""));

        writeln!(
            sock,
            r#"{{"id":2,"jsonrpc":"2.0","error":null,"result":{{"status":"OK"}}}}"#
        )
        .unwrap();
        sock.flush().unwrap();
    });

    let pool_cfg = PoolConfig {
        url: addr.to_string(),
        user: "test_wallet".to_string(),
        pass: "x".to_string(),
        algo: Some(AlgorithmId::CnPico0),
        ..PoolConfig::default()
    };
    let (mut client, initial_job) =
        StratumClient::connect_failover(&[pool_cfg], AlgorithmId::CnPico0).unwrap();
    assert_eq!(client.client_id, "c1");
    let job = initial_job.expect("expected initial job from login response");
    assert_eq!(job.id, "j99");

    let (tx, rx) = std::sync::mpsc::channel();
    let pool = WorkerPool::start(2, job, tx, Some(64));
    let share = rx.recv().unwrap();
    let _ = pool.stop();

    let status = client.submit(&share).unwrap();
    assert_eq!(status, "OK");
    server.join().unwrap();
}

#[test]
fn tdd_http_summary_api_with_bearer_auth() {
    let metrics = ApiMetrics {
        worker_id: "ci-worker".to_string(),
        algo: AlgorithmId::Rx0,
        threads: 2,
        huge_pages: true,
        restricted: true,
        gpu_statuses: vec![xmrs::gpu_runtime::GpuRuntimeStatus::Disabled],
        config_summary_json: r#"{"algo":"rx/0","threads":2}"#.to_string(),
        accepted: Arc::new(AtomicU64::new(3)),
        rejected: Arc::new(AtomicU64::new(1)),
        total_hashes: Arc::new(AtomicU64::new(200)),
        started_at: Instant::now(),
    };
    let srv = ApiServer::start("127.0.0.1", 0, Some("secret123".to_string()), metrics).unwrap();
    let addr = srv.addr;

    // 1. Missing token -> 401
    let mut s1 = std::net::TcpStream::connect(addr).unwrap();
    s1.write_all(b"GET /2/summary HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut r1 = String::new();
    s1.read_to_string(&mut r1).unwrap();
    assert!(r1.starts_with("HTTP/1.1 401"));

    // 2. Valid Bearer token -> 200 JSON
    let mut s2 = std::net::TcpStream::connect(addr).unwrap();
    s2.write_all(
        b"GET /2/summary HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer secret123\r\n\r\n",
    )
    .unwrap();
    let mut r2 = String::new();
    s2.read_to_string(&mut r2).unwrap();
    assert!(r2.starts_with("HTTP/1.1 200"));
    assert!(r2.contains("\"worker_id\":\"ci-worker\""));
    assert!(r2.contains("\"shares_good\":3"));
    assert!(r2.contains("\"isa_class\":\""));
    assert!(r2.contains("\"bit_width\":"));

    srv.stop();
}

#[test]
fn tdd_multi_arch_cisc_risc_16_to_64_bit() {
    let profile = CpuProfile::detect();
    assert!(!profile.brand.is_empty());
    assert!(CpuArch::all_supported().len() >= 24);
    assert_eq!(CpuArch::X86_16.bit_width(), BitWidth::Bit16);
    assert_eq!(CpuArch::X86_16.isa_class(), IsaClass::Cisc);
    assert_eq!(CpuArch::Avr.bit_width(), BitWidth::Bit16);
    assert_eq!(CpuArch::Avr.isa_class(), IsaClass::Risc);
    assert_eq!(CpuArch::S390x.isa_class(), IsaClass::Cisc);
    assert_eq!(CpuArch::Aarch64.isa_class(), IsaClass::Risc);
    assert_eq!(CpuArch::RiscV64.isa_class(), IsaClass::Risc);
    assert_eq!(AlgorithmId::Cn0.effective_scratchpad(BitWidth::Bit16), 4096);
    assert_eq!(AlgorithmId::Cn0.effective_scratchpad(BitWidth::Bit8), 256);
    assert_eq!(AlgorithmId::Cn0.effective_scratchpad(BitWidth::Bit4), 64);
    assert_eq!(AlgorithmId::Cn0.effective_scratchpad(BitWidth::Bit2), 16);
}

#[test]
fn tdd_2_4_8_bit_micro_pow_and_gpu_profiles() {
    let h2 = micro_pow_hash(b"block", BitWidth::Bit2);
    let h4 = micro_pow_hash(b"block", BitWidth::Bit4);
    let h8 = micro_pow_hash(b"block", BitWidth::Bit8);
    assert_ne!(h2, h4);
    assert_ne!(h4, h8);

    assert_eq!(CpuArch::Intel3002.bit_width(), BitWidth::Bit2);
    assert_eq!(CpuArch::Intel4004.bit_width(), BitWidth::Bit4);
    assert_eq!(CpuArch::Z80.bit_width(), BitWidth::Bit8);

    let iris = GpuModel::IntelIris.launch_config(AlgorithmId::Rx0);
    let h200 = GpuModel::NvidiaHopperH200.launch_config(AlgorithmId::Rx0);
    assert_eq!(GpuModel::IntelIris.tier(), GpuTier::UltraLowIntegrated);
    assert_eq!(GpuModel::NvidiaHopperH200.tier(), GpuTier::DataCenterFlagship);
    assert_eq!(iris.backend, GpuBackend::OpenCl);
    assert_eq!(h200.backend, GpuBackend::Cuda);
    assert!(iris.vram_budget_mb < h200.vram_budget_mb);
}

#[test]
fn tdd_benchmark_and_config_json() {
    let json = include_str!("../config.json");
    let cfg = Config::from_json_str(json).unwrap();
    assert_eq!(cfg.pools[0].url, "donate.v2.xmrig.com:3333");

    let res = run_benchmark(AlgorithmId::CnPico0, 2, 16);
    assert_eq!(res.hashes, 16);
    assert!(res.hashrate_hps > 0.0);
}

#[test]
fn tdd_hopper_h100_h200_4s_run_limit() {
    assert_eq!(GpuModel::NvidiaHopperH100.max_run_secs(), Some(4));
    assert_eq!(GpuModel::NvidiaHopperH200.max_run_secs(), Some(4));
    assert_eq!(GpuModel::NvidiaHopperH100.strict_max_run_secs(), Some(2));
    assert_eq!(GpuModel::NvidiaHopperH200.strict_max_run_secs(), Some(2));
    assert_eq!(GpuModel::IntelIris.max_run_secs(), None);
    assert_eq!(GpuModel::NvidiaBlackwellB200.max_run_secs(), None);

    let h100_args: Vec<String> = vec!["xmrs", "--gpu-model=h100"]
        .into_iter()
        .map(String::from)
        .collect();
    let h200_args: Vec<String> = vec!["xmrs", "--gpu-model=h200"]
        .into_iter()
        .map(String::from)
        .collect();
    let strict_args: Vec<String> = vec!["xmrs", "--gpu-model=h200", "--hopper-2s"]
        .into_iter()
        .map(String::from)
        .collect();
    let override_args: Vec<String> = vec!["xmrs", "--gpu-model=h100", "--max-run-secs=2"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        Config::from_args(&h100_args).unwrap().effective_max_run_secs(),
        Some(4)
    );
    assert_eq!(
        Config::from_args(&h200_args).unwrap().effective_max_run_secs(),
        Some(4)
    );
    assert_eq!(
        Config::from_args(&strict_args).unwrap().effective_max_run_secs(),
        Some(2)
    );
    assert_eq!(
        Config::from_args(&override_args).unwrap().effective_max_run_secs(),
        Some(2)
    );

    let res = run_benchmark_with_limit(
        AlgorithmId::CnPico0,
        2,
        u64::MAX,
        GpuModel::NvidiaHopperH200.strict_max_run_secs(),
    );
    assert_eq!(res.max_run_secs, Some(2));
    assert!(res.hashes > 0);
    assert!(res.elapsed_secs >= 1.9 && res.elapsed_secs < 6.0);
}

#[test]
fn tdd_all_intel_and_amd_integrated_gpus() {
    let all_igpus = [
        GpuModel::IntelGma,
        GpuModel::IntelHdLegacy,
        GpuModel::IntelHdModern,
        GpuModel::IntelIris,
        GpuModel::IntelUhd,
        GpuModel::IntelIrisXe,
        GpuModel::IntelArcIgpu,
        GpuModel::AtiRadeonXpress,
        GpuModel::AmdTeraScaleApu,
        GpuModel::AmdGcnApu,
        GpuModel::AmdRadeonIntegrated,
        GpuModel::AmdRdna2Igpu,
        GpuModel::AmdRdna3Igpu,
        GpuModel::AmdRdna35Igpu,
    ];
    for g in all_igpus {
        assert!(g.is_integrated());
        assert_eq!(GpuModel::parse(g.name()), Some(g));
        let cfg = g.launch_config(AlgorithmId::Rx0);
        assert!(cfg.workgroup_size >= 64);
        assert!(cfg.vram_budget_mb >= 128);
        assert_eq!(cfg.max_run_secs, None);
    }

    let intel_arc = xmrs::gpu::GpuDevice {
        node: "card0".to_string(),
        vendor: xmrs::gpu::GpuVendor::Intel,
        device_id: "0x7d55".to_string(),
        backend: GpuBackend::OneApi,
    };
    let amd_rdna35 = xmrs::gpu::GpuDevice {
        node: "card1".to_string(),
        vendor: xmrs::gpu::GpuVendor::Amd,
        device_id: "0x150e".to_string(),
        backend: GpuBackend::Rocm,
    };
    assert_eq!(intel_arc.inferred_model(), Some(GpuModel::IntelArcIgpu));
    assert_eq!(amd_rdna35.inferred_model(), Some(GpuModel::AmdRdna35Igpu));
}

#[test]
fn tdd_historical_and_smartphone_cpus() {
    assert_eq!(CpuArch::all_supported().len(), 126);

    let smartphone_aliases = [
        ("mediatek", CpuArch::MediaTekDimensity),
        ("dimensity-9400", CpuArch::MediaTekDimensity),
        ("helio", CpuArch::MediaTekDimensity),
        ("snapdragon", CpuArch::QualcommSnapdragon),
        ("sd8elite", CpuArch::QualcommSnapdragon),
        ("cortex-a64", CpuArch::ArmCortexA64),
        ("cortex-x925", CpuArch::ArmCortexA64),
        ("cortex-a32", CpuArch::ArmCortexA32),
        ("cortex-m", CpuArch::ArmCortexM),
        ("apple-a", CpuArch::AppleASeries),
        ("exynos2400", CpuArch::SamsungExynos),
        ("tensor-g4", CpuArch::GoogleTensor),
        ("kirin9000", CpuArch::HiSiliconKirin),
        ("unisoc", CpuArch::UnisocTiger),
        ("tegra", CpuArch::NvidiaTegra),
        ("xring", CpuArch::XiaomiXring),
        ("omap", CpuArch::TiOmap),
        ("pxa", CpuArch::MarvellPxa),
        ("atom-mobile", CpuArch::IntelAtomMobile),
    ];
    for (alias, expected) in smartphone_aliases {
        assert_eq!(CpuArch::parse(alias), Some(expected));
        assert_eq!(expected.category(), CpuCategory::Smartphone);
    }

    let historical_aliases = [
        ("eniac", CpuArch::EniacVacuum),
        ("ibm704", CpuArch::Ibm704),
        ("s360", CpuArch::IbmSystem360),
        ("pdp8", CpuArch::DecPdp8),
        ("vax", CpuArch::DecVax),
        ("alpha", CpuArch::DecAlpha),
        ("parisc", CpuArch::HpPaRisc),
        ("ia64", CpuArch::IntelItanium),
        ("i960", CpuArch::IntelI960),
        ("sh", CpuArch::SuperH),
        ("cdp1802", CpuArch::Rca1802),
        ("f8", CpuArch::FairchildF8),
        ("65816", CpuArch::Wdc65816),
        ("tms9900", CpuArch::TiTms9900),
        ("ns32k", CpuArch::Ns32000),
        ("arm2", CpuArch::AcornArm2),
        ("transputer", CpuArch::Transputer),
        ("cray", CpuArch::CrayVector),
        ("e2k", CpuArch::Elbrus),
        ("cell", CpuArch::CellBbe),
    ];
    for (alias, expected) in historical_aliases {
        assert_eq!(CpuArch::parse(alias), Some(expected));
        assert_eq!(expected.category(), CpuCategory::Historical);
    }
}

#[test]
fn tdd_amiga_atari_frontech_hcl_hardware() {
    let cpu_cases = [
        ("amiga", CpuArch::AmigaM68k, CpuCategory::Historical),
        ("amiga-1200", CpuArch::AmigaM68k, CpuCategory::Historical),
        ("atari-2600", CpuArch::Atari8Bit, CpuCategory::Historical),
        ("atari", CpuArch::AtariStFalcon, CpuCategory::Historical),
        ("atari-falcon", CpuArch::AtariStFalcon, CpuCategory::Historical),
        ("frontech", CpuArch::FrontechX86, CpuCategory::DesktopServer),
        ("frontech-h61", CpuArch::FrontechX86, CpuCategory::DesktopServer),
        ("hcl-busybee", CpuArch::HclHistorical, CpuCategory::Historical),
        ("hcl", CpuArch::HclDesktop, CpuCategory::DesktopServer),
        ("hcl-infiniti", CpuArch::HclDesktop, CpuCategory::DesktopServer),
    ];
    for (alias, expected_arch, expected_cat) in cpu_cases {
        let parsed = CpuArch::parse(alias).unwrap();
        assert_eq!(parsed, expected_arch);
        assert_eq!(parsed.category(), expected_cat);
    }

    let gpu_cases = [
        ("amiga-aga", GpuModel::AmigaCustomChipset),
        ("amiga-ocs", GpuModel::AmigaCustomChipset),
        ("atari-gpu", GpuModel::AtariChipset),
        ("atari-videl", GpuModel::AtariChipset),
        ("frontech-gpu", GpuModel::FrontechOnboardGpu),
        ("frontech-g41", GpuModel::FrontechOnboardGpu),
        ("hcl-gpu", GpuModel::HclOnboardGpu),
        ("hcl-infiniti-gpu", GpuModel::HclOnboardGpu),
    ];
    for (alias, expected_gpu) in gpu_cases {
        let parsed = GpuModel::parse(alias).unwrap();
        assert_eq!(parsed, expected_gpu);
        assert!(parsed.is_integrated());
    }
}

#[test]
fn tdd_shakti_riscv_processors() {
    let shakti_cases = [
        ("shakti-e", CpuArch::ShaktiEClass, BitWidth::Bit32, CpuCategory::Embedded),
        ("pinaka", CpuArch::ShaktiEClass, BitWidth::Bit32, CpuCategory::Embedded),
        ("parashu", CpuArch::ShaktiEClass, BitWidth::Bit32, CpuCategory::Embedded),
        ("moushik", CpuArch::ShaktiEClass, BitWidth::Bit32, CpuCategory::Embedded),
        ("shakti", CpuArch::ShaktiCClass, BitWidth::Bit64, CpuCategory::DesktopServer),
        ("vajra", CpuArch::ShaktiCClass, BitWidth::Bit64, CpuCategory::DesktopServer),
        ("risecreek", CpuArch::ShaktiCClass, BitWidth::Bit64, CpuCategory::DesktopServer),
        ("shakti-i", CpuArch::ShaktiIClass, BitWidth::Bit64, CpuCategory::DesktopServer),
    ];
    for (alias, expected_arch, expected_width, expected_cat) in shakti_cases {
        let parsed = CpuArch::parse(alias).unwrap();
        assert_eq!(parsed, expected_arch);
        assert_eq!(parsed.bit_width(), expected_width);
        assert_eq!(parsed.isa_class(), IsaClass::Risc);
        assert_eq!(parsed.category(), expected_cat);
    }
}

#[test]
fn tdd_http_backends_and_restricted_config() {
    let metrics = ApiMetrics {
        worker_id: "backend-worker".to_string(),
        algo: AlgorithmId::Cn0,
        threads: 2,
        huge_pages: true,
        restricted: true,
        gpu_statuses: xmrs::gpu_runtime::init_gpu_backends(true, false),
        config_summary_json: r#"{"algo":"cn/0","threads":2}"#.to_string(),
        accepted: Arc::new(AtomicU64::new(0)),
        rejected: Arc::new(AtomicU64::new(0)),
        total_hashes: Arc::new(AtomicU64::new(0)),
        started_at: Instant::now(),
    };
    let srv = ApiServer::start("127.0.0.1", 0, None, metrics).unwrap();
    let addr = srv.addr;

    let mut s_back = std::net::TcpStream::connect(addr).unwrap();
    s_back
        .write_all(b"GET /2/backends HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut r_back = String::new();
    s_back.read_to_string(&mut r_back).unwrap();
    assert!(r_back.starts_with("HTTP/1.1 200"));
    assert!(r_back.contains("\"type\":\"cpu\""));
    assert!(r_back.contains("\"hw_aes\":"));

    let mut s_cfg = std::net::TcpStream::connect(addr).unwrap();
    s_cfg
        .write_all(b"GET /1/config HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut r_cfg = String::new();
    s_cfg.read_to_string(&mut r_cfg).unwrap();
    assert!(r_cfg.starts_with("HTTP/1.1 403"));

    srv.stop();
}

#[test]
fn tdd_argon2_kawpow_and_ghostrider_hash_blob() {
    let blob = [0x42u8; 76];
    let seed = [0x13u8; 32];
    let b2 = blake2b_256(&blob);
    let ar2 = xmrs::crypto::hash_blob(AlgorithmId::Ar2Chukwa, &blob, &seed);
    let kp = xmrs::crypto::hash_blob(AlgorithmId::KawPowRvn, &blob, &seed);
    let gr = xmrs::crypto::hash_blob(AlgorithmId::GhostRiderRtm, &blob, &seed);
    assert_ne!(ar2, b2);
    assert_ne!(kp, b2);
    assert_ne!(gr, b2);
    assert_ne!(ar2, kp);
}

#[test]
fn legacy_cpus_4bit_to_64bit_execute_and_parse() {
    let blob = [0x2au8; 76];
    let seed = [0x17u8; 32];
    let cases = [
        ("i4040", CpuArch::Intel4040, BitWidth::Bit4, false),
        ("pps4", CpuArch::RockwellPps4, BitWidth::Bit4, false),
        ("am2901", CpuArch::AmdAm2901, BitWidth::Bit4, false),
        ("i8008", CpuArch::Intel8008, BitWidth::Bit8, false),
        ("m6809", CpuArch::Motorola6809, BitWidth::Bit8, false),
        ("sm83", CpuArch::SharpSm83, BitWidth::Bit8, false),
        ("pace16", CpuArch::NationalPace, BitWidth::Bit16, false),
        ("h8", CpuArch::RenesasH8, BitWidth::Bit16, false),
        ("dgnova", CpuArch::DataGeneralNova, BitWidth::Bit16, false),
        ("m88k", CpuArch::Motorola88k, BitWidth::Bit32, true),
        ("am29k", CpuArch::Amd29k, BitWidth::Bit32, true),
        ("tricore", CpuArch::InfineonTriCore, BitWidth::Bit32, true),
        ("r4000", CpuArch::MipsR4000, BitWidth::Bit64, true),
        ("ultrasparc", CpuArch::SunUltraSparc, BitWidth::Bit64, true),
    ];
    for (alias, expected, width, full_cn) in cases {
        let parsed = CpuArch::parse(alias).unwrap();
        assert_eq!(parsed, expected);
        let prof = parsed.exec_profile();
        assert_eq!(prof.bit_width, width);
        assert_eq!(prof.supports_full_cn, full_cn);
        let h1 = xmrs::crypto::hash_blob_for_arch(AlgorithmId::CnPico0, &blob, &seed, parsed);
        let h2 = xmrs::crypto::hash_blob_for_arch(AlgorithmId::CnPico0, &blob, &seed, parsed);
        assert_eq!(h1, h2);
    }

    let bench_4 = xmrs::bench::run_benchmark_for_arch(
        AlgorithmId::CnPico0,
        2,
        16,
        None,
        Some(CpuArch::Intel4040),
    );
    assert_eq!(bench_4.hashes, 16);
    assert_eq!(bench_4.cpu_arch, Some(CpuArch::Intel4040));
}

#[test]
fn config_parses_cpu_arch_flag() {
    let args: Vec<String> = vec!["xmrs", "--cpu-arch=i4040", "--bench=16"]
        .into_iter()
        .map(String::from)
        .collect();
    let cfg = xmrs::config::Config::from_args(&args).unwrap();
    assert_eq!(cfg.cpu_arch, Some(CpuArch::Intel4040));

    let args_sp: Vec<String> = vec!["xmrs", "--cpu-arch", "m88k"]
        .into_iter()
        .map(String::from)
        .collect();
    let cfg_sp = xmrs::config::Config::from_args(&args_sp).unwrap();
    assert_eq!(cfg_sp.cpu_arch, Some(CpuArch::Motorola88k));

    let bad: Vec<String> = vec!["xmrs", "--cpu-arch=nonexistent"]
        .into_iter()
        .map(String::from)
        .collect();
    assert!(xmrs::config::Config::from_args(&bad).is_err());
}
