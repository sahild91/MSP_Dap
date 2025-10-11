use crate::image::*;
use crate::loader::SerialLoader;
use crate::models::*;
use axum::http::version;
use goblin::archive::MAGIC;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{debug, error, info, warn};
#[derive(Debug)]
pub struct Mspm0PartInfo {
    pub part_name: &'static str,
    pub part: u16,
    pub variant: u8,
}

#[derive(Debug)]
pub struct Mspm0FamilyInfo {
    pub family_name: &'static str,
    pub part_num: u16,
    pub part_count: usize,
    pub part_info: &'static [Mspm0PartInfo],
}

static MSPM0L_PARTS: &[Mspm0PartInfo] = &[
    Mspm0PartInfo {
        part_name: "MSPM0L1105TDGS20R",
        part: 0x51db,
        variant: 0x16,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1105TDGS28R",
        part: 0x51db,
        variant: 0x83,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1105TDYYR",
        part: 0x51db,
        variant: 0x54,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1105TRGER",
        part: 0x51db,
        variant: 0x86,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1105TRHBR",
        part: 0x51db,
        variant: 0x68,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1106TDGS20R",
        part: 0x5552,
        variant: 0x4b,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1106TDGS28R",
        part: 0x5552,
        variant: 0x98,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1106TDYYR",
        part: 0x5552,
        variant: 0x9d,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1106TRGER",
        part: 0x5552,
        variant: 0x90,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1106TRHBR",
        part: 0x5552,
        variant: 0x53,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1303SRGER",
        part: 0xef0,
        variant: 0x17,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1303TRGER",
        part: 0xef0,
        variant: 0xe2,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304QDGS20R",
        part: 0xd717,
        variant: 0x91,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304QDGS28R",
        part: 0xd717,
        variant: 0xb6,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304QDYYR",
        part: 0xd717,
        variant: 0xa0,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304QRHBR",
        part: 0xd717,
        variant: 0xa9,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304SDGS20R",
        part: 0xd717,
        variant: 0xfa,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304SDGS28R",
        part: 0xd717,
        variant: 0x73,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304SDYYR",
        part: 0xd717,
        variant: 0xb7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304SRGER",
        part: 0xd717,
        variant: 0x26,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304SRHBR",
        part: 0xd717,
        variant: 0xe4,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304TDGS20R",
        part: 0xd717,
        variant: 0x33,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304TDGS28R",
        part: 0xd717,
        variant: 0xa8,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304TDYYR",
        part: 0xd717,
        variant: 0xf9,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304TRGER",
        part: 0xd717,
        variant: 0xb7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1304TRHBR",
        part: 0xd717,
        variant: 0x5a,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305QDGS20R",
        part: 0x4d03,
        variant: 0xb7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305QDGS28R",
        part: 0x4d03,
        variant: 0x74,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305QDYYR",
        part: 0x4d03,
        variant: 0xec,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305QRHBR",
        part: 0x4d03,
        variant: 0x78,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305SDGS20R",
        part: 0x4d03,
        variant: 0xc7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305SDGS28R",
        part: 0x4d03,
        variant: 0x64,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305SDYYR",
        part: 0x4d03,
        variant: 0x91,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305SRGER",
        part: 0x4d03,
        variant: 0x73,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305SRHBR",
        part: 0x4d03,
        variant: 0x2d,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305TDGS20R",
        part: 0x4d03,
        variant: 0xa0,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305TDGS28R",
        part: 0x4d03,
        variant: 0xfb,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305TDYYR",
        part: 0x4d03,
        variant: 0xde,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305TRGER",
        part: 0x4d03,
        variant: 0xea,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1305TRHBR",
        part: 0x4d03,
        variant: 0x85,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306QDGS20R",
        part: 0xbb70,
        variant: 0x59,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306QDGS28R",
        part: 0xbb70,
        variant: 0xf7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306QDYYR",
        part: 0xbb70,
        variant: 0x9f,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306QRHBR",
        part: 0xbb70,
        variant: 0xc2,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306SDGS20R",
        part: 0xbb70,
        variant: 0xf4,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306SDGS28R",
        part: 0xbb70,
        variant: 0x5,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306SDYYR",
        part: 0xbb70,
        variant: 0xe,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306SRGER",
        part: 0xbb70,
        variant: 0x7f,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306SRHBR",
        part: 0xbb70,
        variant: 0x3c,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306TDGS20R",
        part: 0xbb70,
        variant: 0xa,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306TDGS28R",
        part: 0xbb70,
        variant: 0x63,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306TDYYR",
        part: 0xbb70,
        variant: 0x35,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306TRGER",
        part: 0xbb70,
        variant: 0xaa,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1306TRHBR",
        part: 0xbb70,
        variant: 0x52,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1343TDGS20R",
        part: 0xb231,
        variant: 0x2e,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1344TDGS20R",
        part: 0x40b0,
        variant: 0xd0,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1345TDGS28R",
        part: 0x98b4,
        variant: 0x74,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1346TDGS28R",
        part: 0xf2b5,
        variant: 0xef,
    },
];

static MSPM0G_PARTS: &[Mspm0PartInfo] = &[
    Mspm0PartInfo {
        part_name: "MSPM0G1105TPTR",
        part: 0x8934,
        variant: 0xd,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1105TRGZR",
        part: 0x8934,
        variant: 0xfe,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1106TPMR",
        part: 0x477b,
        variant: 0xd4,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1106TPTR",
        part: 0x477b,
        variant: 0x71,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1106TRGZR",
        part: 0x477b,
        variant: 0xbb,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1106TRHBR",
        part: 0x477b,
        variant: 0x0,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1107TDGS28R",
        part: 0x807b,
        variant: 0x82,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1107TPMR",
        part: 0x807b,
        variant: 0xb3,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1107TPTR",
        part: 0x807b,
        variant: 0x32,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1107TRGER",
        part: 0x807b,
        variant: 0x79,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1107TRGZR",
        part: 0x807b,
        variant: 0x20,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1107TRHBR",
        part: 0x807b,
        variant: 0xbc,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1505SDGS28R",
        part: 0x13c4,
        variant: 0x73,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1505SPMR",
        part: 0x13c4,
        variant: 0x53,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1505SPTR",
        part: 0x13c4,
        variant: 0x3e,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1505SRGER",
        part: 0x13c4,
        variant: 0x47,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1505SRGZR",
        part: 0x13c4,
        variant: 0x34,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1505SRHBR",
        part: 0x13c4,
        variant: 0x30,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1506SDGS28R",
        part: 0x5ae0,
        variant: 0x3a,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1506SPMR",
        part: 0x5ae0,
        variant: 0xf6,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1506SRGER",
        part: 0x5ae0,
        variant: 0x67,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1506SRGZR",
        part: 0x5ae0,
        variant: 0x75,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1506SRHBR",
        part: 0x5ae0,
        variant: 0x57,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1507SDGS28R",
        part: 0x2655,
        variant: 0x6d,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1507SPMR",
        part: 0x2655,
        variant: 0x97,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1507SRGER",
        part: 0x2655,
        variant: 0x83,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1507SRGZR",
        part: 0x2655,
        variant: 0xd3,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G1507SRHBR",
        part: 0x2655,
        variant: 0x4d,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3105SDGS20R",
        part: 0x4749,
        variant: 0x21,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3105SDGS28R",
        part: 0x4749,
        variant: 0xdd,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3105SRHBR",
        part: 0x4749,
        variant: 0xbe,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3106SDGS20R",
        part: 0x54c7,
        variant: 0xd2,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3106SDGS28R",
        part: 0x54c7,
        variant: 0xb9,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3106SRHBR",
        part: 0x54c7,
        variant: 0x67,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3107SDGS20R",
        part: 0xab39,
        variant: 0x5c,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3107SDGS28R",
        part: 0xab39,
        variant: 0xcc,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3107SRHBR",
        part: 0xab39,
        variant: 0xb7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3505SDGS28R",
        part: 0xc504,
        variant: 0x8e,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3505SPMR",
        part: 0xc504,
        variant: 0x1d,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3505SPTR",
        part: 0xc504,
        variant: 0x93,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3505SRGZR",
        part: 0xc504,
        variant: 0xc7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3505SRHBR",
        part: 0xc504,
        variant: 0xe7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3505TDGS28R",
        part: 0xc504,
        variant: 0xdf,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3506SDGS28R",
        part: 0x151f,
        variant: 0x8,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3506SPMR",
        part: 0x151f,
        variant: 0xd4,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3506SPTR",
        part: 0x151f,
        variant: 0x39,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3506SRGZR",
        part: 0x151f,
        variant: 0xfe,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3506SRHBR",
        part: 0x151f,
        variant: 0xb5,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3507SDGS28R",
        part: 0xae2d,
        variant: 0xca,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3507SPMR",
        part: 0xae2d,
        variant: 0xc7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3507SPTR",
        part: 0xae2d,
        variant: 0x3f,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3507SRGZR",
        part: 0xae2d,
        variant: 0xf7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0G3507SRHBR",
        part: 0xae2d,
        variant: 0x4c,
    },
    Mspm0PartInfo {
        part_name: "M0G3107QPMRQ1",
        part: 0x4e2f,
        variant: 0x51,
    },
    Mspm0PartInfo {
        part_name: "M0G3107QPTRQ1",
        part: 0x4e2f,
        variant: 0xc7,
    },
    Mspm0PartInfo {
        part_name: "M0G3107QRGZRQ1",
        part: 0x4e2f,
        variant: 0x8a,
    },
    Mspm0PartInfo {
        part_name: "M0G3107QRHBRQ1",
        part: 0x4e2f,
        variant: 0x9a,
    },
    Mspm0PartInfo {
        part_name: "M0G3107QDGS28RQ1",
        part: 0x4e2f,
        variant: 0xd5,
    },
    Mspm0PartInfo {
        part_name: "M0G3107QDGS28RQ1",
        part: 0x4e2f,
        variant: 0x67,
    },
    Mspm0PartInfo {
        part_name: "M0G3107QDGS20RQ1",
        part: 0x4e2f,
        variant: 0xfd,
    },
    Mspm0PartInfo {
        part_name: "M0G3106QPMRQ1",
        part: 0x54c7,
        variant: 0x08,
    },
    Mspm0PartInfo {
        part_name: "M0G3105QDGS32RQ1",
        part: 0x1349,
        variant: 0x08,
    },
    Mspm0PartInfo {
        part_name: "M0G3106QPTRQ1",
        part: 0x54c7,
        variant: 0x3f,
    },
    Mspm0PartInfo {
        part_name: "M0G3105QDGS28RQ1",
        part: 0x1349,
        variant: 0x1b,
    },
    Mspm0PartInfo {
        part_name: "M0G3106QRGZRQ1",
        part: 0x94ad,
        variant: 0xe6,
    },
    Mspm0PartInfo {
        part_name: "M0G3105QDGS20RQ1",
        part: 0x1349,
        variant: 0xfb,
    },
    Mspm0PartInfo {
        part_name: "M0G3106QRHBRQ1",
        part: 0x94ad,
        variant: 0x20,
    },
    Mspm0PartInfo {
        part_name: "M0G3106QDGS32RQ1",
        part: 0x94ad,
        variant: 0x8d,
    },
    Mspm0PartInfo {
        part_name: "M0G3106QDGS28RQ1",
        part: 0x94ad,
        variant: 0x03,
    },
    Mspm0PartInfo {
        part_name: "M0G3106QDGS20RQ1",
        part: 0x94ad,
        variant: 0x6f,
    },
    Mspm0PartInfo {
        part_name: "M0G3105QPMRQ1",
        part: 0x1349,
        variant: 0xd0,
    },
    Mspm0PartInfo {
        part_name: "M0G3105QPTRQ1",
        part: 0x1349,
        variant: 0xef,
    },
    Mspm0PartInfo {
        part_name: "M0G3105QRGZRQ1",
        part: 0x1349,
        variant: 0x70,
    },
    Mspm0PartInfo {
        part_name: "M0G3105QRHBRQ1",
        part: 0x1349,
        variant: 0x01,
    },
];

static MSPM0C_PARTS: &[Mspm0PartInfo] = &[
    Mspm0PartInfo {
        part_name: "MSPS003F4SPW20R",
        part: 0x57b3,
        variant: 0x70,
    },
    Mspm0PartInfo {
        part_name: "MSPM0C1104SDGS20R",
        part: 0x57b3,
        variant: 0x71,
    },
    Mspm0PartInfo {
        part_name: "MSPM0C1104SRUKR",
        part: 0x57b3,
        variant: 0x73,
    },
    Mspm0PartInfo {
        part_name: "MSPM0C1104SDYYR",
        part: 0x57b3,
        variant: 0x75,
    },
    Mspm0PartInfo {
        part_name: "MSPM0C1104SDDFR",
        part: 0x57b3,
        variant: 0x77,
    },
    Mspm0PartInfo {
        part_name: "MSPM0C1104SDSGR",
        part: 0x57b3,
        variant: 0x79,
    },
];

static MSPM0LX22X_PARTS: &[Mspm0PartInfo] = &[
    Mspm0PartInfo {
        part_name: "MSPM0L1227SRGER",
        part: 0x7c32,
        variant: 0xf1,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1227SPTR",
        part: 0x7c32,
        variant: 0xc9,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1227SPMR",
        part: 0x7c32,
        variant: 0x1c,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1227SPNAR",
        part: 0x7c32,
        variant: 0x91,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1227SPNR",
        part: 0x7c32,
        variant: 0x39,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1228SRGER",
        part: 0x33f7,
        variant: 0x13,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1228SRHBR",
        part: 0x33f7,
        variant: 0x3a,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1228SRGZR",
        part: 0x33f7,
        variant: 0xbc,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1228SPTR",
        part: 0x33f7,
        variant: 0xf8,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1228SPMR",
        part: 0x33f7,
        variant: 0xce,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1228SPNAR",
        part: 0x33f7,
        variant: 0x59,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L1228SPNR",
        part: 0x33f7,
        variant: 0x7,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2227SRGZR",
        part: 0x5e8f,
        variant: 0x90,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2227SPTR",
        part: 0x5e8f,
        variant: 0xa,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2227SPMR",
        part: 0x5e8f,
        variant: 0x6d,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2227SPNAR",
        part: 0x5e8f,
        variant: 0x24,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2227SPNR",
        part: 0x5e8f,
        variant: 0x68,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2228SRGZR",
        part: 0x2c38,
        variant: 0xb8,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2228SPTR",
        part: 0x2c38,
        variant: 0x25,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2228SPMR",
        part: 0x2c38,
        variant: 0x6e,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2228SPNAR",
        part: 0x2c38,
        variant: 0x63,
    },
    Mspm0PartInfo {
        part_name: "MSPM0L2228SPNR",
        part: 0x2c38,
        variant: 0x3c,
    },
];

static MSPM0_FAMILIES: &[Mspm0FamilyInfo] = &[
    Mspm0FamilyInfo {
        family_name: "MSPM0L",
        part_num: 0xbb82,
        part_count: MSPM0L_PARTS.len(),
        part_info: MSPM0L_PARTS,
    },
    Mspm0FamilyInfo {
        family_name: "MSPM0Lx22x",
        part_num: 0xbb9f,
        part_count: MSPM0LX22X_PARTS.len(),
        part_info: MSPM0LX22X_PARTS,
    },
    Mspm0FamilyInfo {
        family_name: "MSPM0G",
        part_num: 0xbb88,
        part_count: MSPM0G_PARTS.len(),
        part_info: MSPM0G_PARTS,
    },
    Mspm0FamilyInfo {
        family_name: "MSPM0C",
        part_num: 0xbba1,
        part_count: MSPM0C_PARTS.len(),
        part_info: MSPM0C_PARTS,
    },
];

#[derive(Debug, Clone)]
pub struct Mspm0FlashBank {
    /// Chip id register
    pub did: u32,
    /// Device Unique ID register
    pub traceid: u32,
    pub version: u8,

    pub name: String,

    /// Decoded flash information
    pub data_flash_size_kb: u32,
    pub main_flash_size_kb: u32,
    pub main_flash_num_banks: u32,
    pub sector_size: u32,
    /// Decoded SRAM information
    pub sram_size_kb: u32,

    /// Flash word size: 64 bit = 8, 128bit = 16 bytes
    pub flash_word_size_bytes: u8,

    /// Protection register stuff
    pub protect_reg_base: u32,
    pub protect_reg_count: u32,

    /// Flashctl version: A - CMDWEPROTA/B, B- CMDWEPROTB
    pub flash_version: u8,
}
static MSPM0_FCTL_FAIL_DECODE_STRINGS: &[(u8, &str)] = &[
    (2, "CMDINPROGRESS"),
    (4, "FAILWEPROT"),
    (5, "FAILVERIFY"),
    (6, "FAILILLADDR"),
    (7, "FAILMODE"),
    (12, "FAILMISC"),
];
/// Extract a bitfield helper function
fn mspm0_extract_val(var: u32, hi: u8, lo: u8) -> u32 {
    let mask = ((1u32 << (hi - lo + 1)) - 1) << lo;
    (var & mask) >> lo
}
pub fn mspm0_address_check() {
    todo!()
}
pub fn mspm0_probe(loader: &mut SerialLoader) -> Result<Mspm0FlashBank, String> {
    let did = loader
        .read_word(mspm0_factory::DID)
        .map_err(|e| format!("Failed to read DID: {}", e))?;
    debug!("Read DID: 0x{:08X}", did);
    if did == mspm0_constants::NO_ID_FOUND {
        return Err("No device ID found".to_string());
    }
    let trace_id = loader
        .read_word(mspm0_factory::TRACEID)
        .map_err(|e| format!("Failed to read TRACEID: {}", e))?;
    debug!("Read TRACEID: 0x{:08X}", trace_id);
    let user_id = loader
        .read_word(mspm0_factory::USERID)
        .map_err(|e| format!("Failed to read USERID: {}", e))?;
    debug!("Read USERID: 0x{:08X}", user_id);
    let flash_ram = loader
        .read_word(mspm0_factory::SRAMFLASH)
        .map_err(|e| format!("Failed to read SRAMFLASH: {}", e))?;
    debug!("Read SRAMFLASH: 0x{:08X}", flash_ram);
    let flash_desc = loader
        .read_word(mspm0_fctl::REG_DESC)
        .map_err(|e| format!("Failed to read FLASH DESC: {}", e))?;
    debug!("Read FLASH DESC: 0x{:08X}", flash_desc);

    let version = mspm0_extract_val(did, 31, 28) as u8;
    let pnum = mspm0_extract_val(did, 27, 12) as u16;
    let variant = mspm0_extract_val(user_id, 23, 16) as u8;
    let part = mspm0_extract_val(user_id, 15, 0) as u16;
    let manufacturer = mspm0_extract_val(did, 11, 1);
    let fixed_bit = mspm0_extract_val(did, 0, 0) as u8;
    if !(manufacturer == mspm0_constants::TI_MANUFACTURER_ID && fixed_bit == 1) {
        return Err(format!("Unknown manufacturer ID: 0x{:X}", manufacturer));
    }
    let mut mspm0_finf = MSPM0_FAMILIES;
    let mut minfo_idx = 0xff;
    let mut probe_status = mspm0_constants::NO_ID_FOUND;
    let mut minfo: Option<&Mspm0FamilyInfo> = None;
    // Check if we at least know the family of devices
    for (fidx, finfo) in mspm0_finf.iter().enumerate() {
        if finfo.part_num == pnum {
            minfo_idx = fidx;
            minfo = Some(finfo);
            probe_status = mspm0_constants::DEV_ID_FOUND;
            break;
        }
    }
    let mut pinfo_idx = 0xff;
    // If we can identify the part number then we will attempt to identify
    // the specific chip. Otherwise, if we do not know the part number then
    // it would be useless to identify the specific chip.
    if probe_status == mspm0_constants::DEV_ID_FOUND {
        if let Some(finfo) = minfo {
            for (pidx, pinfo) in finfo.part_info.iter().enumerate() {
                if pinfo.part == part && pinfo.variant == variant {
                    pinfo_idx = pidx;
                    probe_status = mspm0_constants::DEV_PART_ID_FOUND;
                    break;
                }
            }
        }
    }
    /*
     * We will check the status of our probe within this switch-case statement
     * using these three scenarios.
     *
     * 1) Device, part, and variant ID is unknown.
     * 2) Device ID is known but the part/variant ID is unknown.
     * 3) Device ID and part/variant ID is known
     *
     * For scenario 1, we allow the user to continue because if the
     * manufacturer matches TI's JEDEC value and ALWAYS_1 from the device ID
     * field is correct then the assumption the user is using an MSPM0 device
     * can be made.
     */
    let mut name = String::new();
    match probe_status {
        mspm0_constants::NO_ID_FOUND => {
            return Err("No valid device ID found".to_string());
        }
        mspm0_constants::DEV_ID_FOUND => {
            warn!("Unknown part/variant ID");
            warn!("Device ID: 0x{:04X}", pnum);
            if let Some(finfo) = minfo {
                warn!("Device family: {}", finfo.family_name);
            }
            warn!("Part ID: 0x{:04X}", part);
            warn!("Variant ID: 0x{:02X}", variant);
            warn!("Continuing with probe, but flash parameters may be incorrect");
        }
        mspm0_constants::DEV_PART_ID_FOUND => {
            if let Some(finfo) = minfo {
                if pinfo_idx != 0xff {
                    let pinfo = &finfo.part_info[pinfo_idx];
                    name = pinfo.part_name.to_string();
                    info!("Found part: {}", pinfo.part_name);
                }
            }
        }
        _ => {
            return Err("Invalid probe status".to_string());
        }
    }
    let flash_version = mspm0_extract_val(flash_desc, 15, 12);
    let msp_info = Mspm0FlashBank {
        did,
        traceid: trace_id,
        version,
        name,
        data_flash_size_kb: mspm0_extract_val(flash_ram, 31, 26),
        main_flash_size_kb: mspm0_extract_val(flash_ram, 11, 0),
        main_flash_num_banks: mspm0_extract_val(flash_ram, 13, 12) + 1,
        sector_size: 0x400,
        sram_size_kb: mspm0_extract_val(flash_ram, 25, 16),
        /*
         * Hardcode flash_word_size unless we find some other pattern
         * See section 7.7 (Foot note mentions the flash word size).
         * almost all values seem to be 8 bytes, but if there are variance,
         * then we should update mspm0_part_info structure with this info.
         */
        flash_word_size_bytes: 8,
        protect_reg_base: if flash_version >= mspm0_fctl::FEATURE_VER_B {
            mspm0_fctl::REG_CMDWEPROTB
        } else {
            mspm0_fctl::REG_CMDWEPROTA
        },
        protect_reg_count: if flash_version >= mspm0_fctl::FEATURE_VER_B {
            1
        } else {
            3
        },
        flash_version: flash_version as u8,
    };

    Ok(msp_info)
}
macro_rules! bit {
    ($nr:expr) => {
        1u32 << ($nr)
    };
}
fn bit(nr: u32) -> u32 {
    !(1u32 << nr)
}
/// Simple and low overhead fetching of ms counter. Use only
/// the difference between ms counters returned from this fn.
fn timeval_ms() -> Result<i64, String> {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => Ok(duration.as_millis() as i64),
        Err(_) => Err("Failed to get system time".to_string()),
    }
}
fn mspm0_fctl_get_sector_reg(
    msp_info: &Mspm0FlashBank,
    addr: u32,
    reg: &mut u32,
    sector_mask: &mut u32,
) {
    let sector_num = addr >> 10;
    let sector_in_bank = sector_num;
    let phys_sector_num = sector_num;
    let mut sysctl_sec_status: u32;
    let exec_upper_bank: u32;
    if msp_info.flash_version < (mspm0_fctl::FEATURE_VER_B as u8) {
        // Use CMDWEPROTA
        if phys_sector_num < 32 {
            *sector_mask = bit(phys_sector_num);
            *reg = mspm0_fctl::REG_CMDWEPROTA;
        }
        // Use CMDWEPROTB
        if phys_sector_num >= 32 && sector_in_bank < 256 {
            if msp_info.main_flash_num_banks > 1 {
                *sector_mask = bit(sector_in_bank / 8);
            } else {
                *sector_mask = bit((phys_sector_num - 32) / 8);
            }
            *reg = mspm0_fctl::REG_CMDWEPROTB;
        }
    } else {
        *sector_mask = bit((phys_sector_num / 8) % 32);
        *reg = mspm0_fctl::REG_CMDWEPROTB;
    }
    // info!(
    //     "mspm0_fctl_get_sector_reg: addr=0x{:08X}, sector_num={}, phys_sector_num={}, sector_in_bank={}, reg=0x{:08X}, sector_mask=0x{:08X}",
    //     addr,
    //     sector_num,
    //     phys_sector_num,
    //     sector_in_bank,
    //     *reg,
    //     *sector_mask
    // );
}
fn mspm0_fctl_unprotect_sector(
    loader: &mut SerialLoader,
    msp_info: &Mspm0FlashBank,
    addr: u32,
) -> Result<(), String> {
    let mut reg: u32 = 0x0;
    let mut sector_mask = 0x0;
    mspm0_fctl_get_sector_reg(msp_info, addr, &mut reg, &mut sector_mask);
    // debug!("Unprotecting sector at 0x{:08X}, reg=0x{:08X}, mask=0x{:08X}", addr, reg, sector_mask);
    loader.write_word(reg, sector_mask).map_err(|e| {
        format!(
            "Failed to write unprotect sector mask to 0x{:08X}: {}",
            reg, e
        )
    })?;
    debug!("write address 0x{:08X} , val 0x{:08X}", reg, sector_mask);
    Ok(())
}
fn mspm0_fctl_cfg_command(
    loader: &mut SerialLoader,
    addr: u32,
    cmd: u32,
    byte_en: u32,
) -> Result<(), String> {
    /*
     * Configure the flash operation within the CMDTYPE register, byte_en
     * bits if needed, and then set the address where the flash operation
     * will execute.
     */
    loader
        .write_word(mspm0_fctl::REG_CMDTYPE, cmd)
        .map_err(|e| format!("Failed to write CMDTYPE to CTL: {}", e))?;
    debug!(
        "write address 0x{:08X} , val 0x{:08X}",
        mspm0_fctl::REG_CMDTYPE,
        cmd
    );
    if byte_en != 0 {
        loader
            .write_word(mspm0_fctl::REG_CMDBYTEN, 0x000001ff)
            .map_err(|e| format!("Failed to write CMDBYTEN to CTL: {}", e))?;
        debug!(
            "write address 0x{:08X} , val 0x{:08X}",
            mspm0_fctl::REG_CMDBYTEN,
            0x000001ff
        );
    }
    loader
        .write_word(mspm0_fctl::REG_CMDADDR, addr)
        .map_err(|e| format!("Failed to write CMDADDR to CTL: {}", e))?;
    debug!(
        "write address 0x{:08X} , val 0x{:08X}",
        mspm0_fctl::REG_CMDADDR,
        addr
    );

    Ok(())
}
fn mspm0_fctl_wait_cmd_ok(loader: &mut SerialLoader) -> Result<(), String> {
    let mut return_code: u32 = 0;
    let mut start_ms: i64;
    let mut elapsed_ms: i64;
    start_ms = timeval_ms()?;
    while (return_code & mspm0_fctl::STATCMD_CMDDONE_MASK) != mspm0_fctl::STATCMD_CMDDONE_STATDONE {
        return_code = loader
            .read_word(mspm0_fctl::REG_STATCMD)
            .map_err(|e| format!("Failed to read STATCMD from CTL: {}", e))?;
        debug!(
            "read address 0x{:08X} , val 0x{:08X}",
            mspm0_fctl::REG_STATCMD,
            return_code
        );
        elapsed_ms = timeval_ms()? - start_ms;
        if elapsed_ms > 500 {
            //keep waiting, we might be erasing a large sector
            warn!(
                "mspm0_fctl_wait_cmd_ok: waiting for command to complete, elapsed time {} ms",
                elapsed_ms
            );
        }
        if elapsed_ms > (mspm0_constants::FLASH_TIMEOUT_MS as i64) {
            break;
        }
    }
    if (return_code & mspm0_fctl::STATCMD_CMDPASS_MASK) != mspm0_fctl::STATCMD_CMDPASS_STATPASS {
        debug!("Flash command failed");
        return Err("Flash operation timed out".to_string());
    }
    Ok(())
}
fn mspm0_fctl_sector_erase(
    loader: &mut SerialLoader,
    msp_info: &Mspm0FlashBank,
    addr: u32,
) -> Result<(), String> {
    /*
     * TRM Says:
     * Note that the CMDWEPROTx registers are reset to a protected state
     * at the end of all program and erase operations.  These registers
     * must be re-configured by software before a new operation is
     * initiated.
     *
     * This means that as we start erasing sector by sector, the protection
     * registers are reset and need to be unprotected *again* for the next
     * erase operation. Unfortunately, this means that we cannot do a unitary
     * unprotect operation independent of flash erase operation
     */
    match mspm0_fctl_unprotect_sector(loader, msp_info, addr) {
        Ok(_) => {
            //Actual erase operation
            mspm0_fctl_cfg_command(
                loader,
                addr,
                mspm0_fctl::CMDTYPE_COMMAND_ERASE | mspm0_fctl::CMDTYPE_SIZE_SECTOR,
                0,
            )?;
            loader
                .write_word(mspm0_fctl::REG_CMDEXEC, mspm0_fctl::CMDEXEC_VAL_EXECUTE)
                .map_err(|e| format!("Failed to write CMDEXEC to CTL: {}", e))?;
            info!(
                "write address 0x{:08X} , val 0x{:08X}",
                mspm0_fctl::REG_CMDEXEC,
                mspm0_fctl::CMDEXEC_VAL_EXECUTE
            );
            //todo!();
            mspm0_fctl_wait_cmd_ok(loader)?;
        }
        Err(e) => {
            return Err(format!(
                "Failed to unprotect sector at 0x{:08X}: {}",
                addr, e
            ));
        }
    }
    Ok(())
}

pub fn mspm0_erase(
    loader: &mut SerialLoader,
    msp_info: Mspm0FlashBank,
    first: u32,
    last: u32,
) -> Result<(), String> {
    let mut protect_reg_cache = vec![0u32; mspm0_constants::MAX_PROTREGS as usize];
    if loader.halt().is_err() {
        return Err("Failed to halt target".to_string());
    }
    if msp_info.did == 0 {
        return Err("No valid device ID found".to_string());
    }
    //Pick a copy of the current protection config for later restoration
    for _i in 0..msp_info.protect_reg_count {
        let retval = loader.read_word(msp_info.protect_reg_base + _i * 4);
        match retval {
            Ok(val) => {
                protect_reg_cache[_i as usize] = val;
            }
            Err(e) => {
                return Err(format!(
                    "Failed to read protection register 0x{:08X}: {}",
                    msp_info.protect_reg_base + _i * 4,
                    e
                ));
            }
        }
    }

    let total_sectors = (last - first) / msp_info.sector_size + 1;
    let mut sector_count = 0;

    for addr in (first..=last).step_by(msp_info.sector_size as usize) {
        sector_count += 1;
        let progress = (sector_count * 100) / total_sectors;
        info!(
            "Erasing sector at 0x{:08X} ({}/{}  {}%)",
            addr, sector_count, total_sectors, progress
        );
        mspm0_fctl_sector_erase(loader, &msp_info, addr)?;
    }
    /*
     * TRM Says:
     * Note that the CMDWEPROTx registers are reset to a protected state
     * at the end of all program and erase operations.  These registers
     * must be re-configured by software before a new operation is
     * initiated
     * Let us just Dump the protection registers back to the system.
     * That way we retain the protection status as requested by the user
     */
    debug!("Restoring protection registers");
    for _i in 0..msp_info.protect_reg_count {
        loader
            .write_word(
                msp_info.protect_reg_base + _i * 4,
                protect_reg_cache[_i as usize],
            )
            .map_err(|e| {
                format!(
                    "Failed to restore protection register 0x{:08X}: {}",
                    msp_info.protect_reg_base + _i * 4,
                    e
                )
            })?;
        debug!(
            "write address 0x{:08X} , val 0x{:08X}",
            msp_info.protect_reg_base + _i * 4,
            protect_reg_cache[_i as usize]
        );
    }
    info!("Flash erase completed");
    Ok(())
}
pub fn mspm0_write(
    loader: &mut SerialLoader,
    msp_info: &Mspm0FlashBank,
    mut buffer: &[u8],
    offset: u32,
    mut count: u32,
) -> Result<(), String> {
    let mut protect_reg_cache = vec![0u32; mspm0_constants::MAX_PROTREGS as usize];
    if loader.halt().is_err() {
        return Err("Failed to halt target".to_string());
    }
    if msp_info.did == 0 {
        return Err("No valid device ID found".to_string());
    }
    //Pick a copy of the current protection config for later restoration
    for _i in 0..msp_info.protect_reg_count {
        let retval = loader.read_word(msp_info.protect_reg_base + _i * 4);
        match retval {
            Ok(val) => {
                protect_reg_cache[_i as usize] = val;
                debug!(
                    "read address 0x{:08X} , val 0x{:08X}",
                    msp_info.protect_reg_base + _i * 4,
                    val
                );
            }
            Err(e) => {
                return Err(format!(
                    "Failed to read protection register 0x{:08X}: {}",
                    msp_info.protect_reg_base + _i * 4,
                    e
                ));
            }
        }
    }
    // Add proper memory offset for bank being written to
    let mut addr = mspm0_memory::FLASH_BASE_MAIN + offset;

    let total_bytes = count;
    let mut bytes_written = 0;

    while count > 0 {
        let num_bytes_to_write: u32;
        let mut bytes_en: u32;
        /*
         * If count is not 64 bit aligned, we will do byte wise op to keep things simple
         * Usually this might mean we need to additional write ops towards
         * trailing edge, but that is a tiny penalty for image downloads.
         * NOTE: we are going to assume the device does not support multi-word
         * programming - there does not seem to be discoverability!
         */
        if count < (msp_info.flash_word_size_bytes as u32) {
            num_bytes_to_write = count;
        } else {
            num_bytes_to_write = msp_info.flash_word_size_bytes as u32;
        }
        /* Data bytes to write */
        bytes_en = (1 << num_bytes_to_write) - 1;
        match msp_info.flash_word_size_bytes {
            8 => {
                bytes_en |= bit(8);
            }
            16 => {
                bytes_en |= bit(16);
                bytes_en |= if num_bytes_to_write > 8 { bit(17) } else { 0 };
            }
            _ => {
                return Err(format!(
                    "Unsupported flash word size: {}",
                    msp_info.flash_word_size_bytes
                ));
            }
        }
        // debug!(
        //     "Writing {} bytes to address 0x{:08X}, bytes_en=0x{:08X}",
        //     num_bytes_to_write,
        //     addr,
        //     bytes_en
        // );
        match mspm0_fctl_cfg_command(
            loader,
            addr,
            mspm0_fctl::CMDTYPE_COMMAND_PROGRAM | mspm0_fctl::CMDTYPE_SIZE_ONEWORD,
            bytes_en,
        ) {
            Ok(_) => {
                mspm0_fctl_unprotect_sector(loader, &msp_info, addr)?;
                //Write buffer  with number of bytes to write to FCTL_REG_CMDDATA0
                // debug!("buffer len {}", buffer.len());
                // debug!("num_bytes_to_write {}", num_bytes_to_write);
                // debug!("count {}", count);
                let data = &buffer[0..num_bytes_to_write as usize];
                loader
                    .write_bytes(mspm0_fctl::REG_CMDDATA0, data)
                    .map_err(|e| format!("Failed to write CMDDATA to CTL: {}", e))?;
                debug!(
                    "write address 0x{:08X} , val {:?}",
                    mspm0_fctl::REG_CMDDATA0,
                    data
                );
                // let mut value: u32 = 0;
                // for i in 0..num_bytes_to_write.min(4) {
                //     value |= (buffer[i as usize] as u32) << (i * 8);
                // }
                // loader
                //     .write_word(mspm0_fctl::REG_CMDDATA0, value)
                //     .map_err(|e| { format!("Failed to write CMDDATA to CTL: {}", e) })?;
                // loader
                //     .write_word(mspm0_fctl::REG_CMDDATA0, value)
                //     .map_err(|e| { format!("Failed to write CMDDATA to CTL: {}", e) })?;

                // //Execute the command
                addr += num_bytes_to_write;
                buffer = &buffer[num_bytes_to_write as usize..];
                count -= num_bytes_to_write;
                bytes_written += num_bytes_to_write;

                // Show progress every 32 Bytes
                if bytes_written % 32 == 0 || count == 0 {
                    let progress = (bytes_written * 100) / total_bytes;
                    info!(
                        "Writing flash: {} / {} bytes ({}%)",
                        bytes_written, total_bytes, progress
                    );
                }

                loader
                    .write_word(mspm0_fctl::REG_CMDEXEC, mspm0_fctl::CMDEXEC_VAL_EXECUTE)
                    .map_err(|e| format!("Failed to write CMDEXEC to CTL: {}", e))?;
                debug!(
                    "write address 0x{:08X} , val 0x{:08X}",
                    mspm0_fctl::REG_CMDEXEC,
                    mspm0_fctl::CMDEXEC_VAL_EXECUTE
                );
                mspm0_fctl_wait_cmd_ok(loader)?;
            }
            Err(e) => {
                return Err(format!("Failed to configure flash write command: {}", e));
            }
        }
    }
    debug!("Restoring protection registers");
    for _i in 0..msp_info.protect_reg_count {
        loader
            .write_word(
                msp_info.protect_reg_base + _i * 4,
                protect_reg_cache[_i as usize],
            )
            .map_err(|e| {
                format!(
                    "Failed to restore protection register 0x{:08X}: {}",
                    msp_info.protect_reg_base + _i * 4,
                    e
                )
            })?;
        debug!(
            "write address 0x{:08X} , val 0x{:08X}",
            msp_info.protect_reg_base + _i * 4,
            protect_reg_cache[_i as usize]
        );
    }
    info!("Flash write completed");
    Ok(())
}
fn flash_write_align_start(
    addr: u64,
    base: u32,
    size: u32,
    write_start_alignment: u32, // num_sectors: u32
) -> u64 {
    if addr < (base as u64) || addr >= (base as u64) + (size as u64) || write_start_alignment <= 1 {
        return addr;
    }
    addr & !((write_start_alignment as u64) - 1)
}
fn flash_write_align_end(addr: u64, base: u32, size: u32, write_end_alignment: u32) -> u64 {
    if addr < (base as u64) || addr >= (base as u64) + (size as u64) || write_end_alignment <= 1 {
        return addr;
    }
    addr | ((write_end_alignment as u64) - 1)
}
fn flash_driver_write(
    loader: &mut SerialLoader,
    msp_info: &Mspm0FlashBank,
    buffer: &[u8],
    offset: u32,
    count: u32,
) -> Result<(), String> {
    debug!("call flash_driver_write()");
    debug!(
        "  bank base 0x{:08X} offset 0x{:08X} count 0x{:08X}",
        msp_info.main_flash_size_kb * 1024,
        offset,
        count
    );
    mspm0_write(loader, msp_info, buffer, offset, count)
}
fn flash_write_unlock_verify(
    loader: &mut SerialLoader,
    msp_info: Mspm0FlashBank,
    image: &Image,
    written: &mut u32,
) {
    let mut section: usize = 0;
    let mut section_offset: u32 = 0;
    let mut padding: Vec<i32> = Vec::new();
    if *written != 0 {
        *written = 0;
    }

    /* allocate padding array based image num_sections */
    let mut padding = vec![0u8; image.sections.len()];
    /* This fn requires all sections to be in ascending order of addresses,
     * whereas an image can have sections out of order. */
    let total_sections = image.sections.len();
    let mut sections: Vec<&ImageSection> = Vec::with_capacity(image.sections.len());
    for i in 0..image.sections.len() {
        sections.push(&image.sections[i]);
    }
    /* loop until we reach end of the image */
    while section < (image.sections.len() as usize) {
        debug!(
            "Processing section {} at 0x{:08X} (size 0x{:X})",
            section,
            sections[section].base_address,
            sections[section].size()
        );
        let mut buffer_idx: u32 = 0;
        let mut buffer: Vec<u8> = Vec::new();
        let mut section_last: u32 = 0;
        let mut run_address = sections[section].base_address + (section_offset as u64);
        let mut run_size = sections[section].size() - section_offset;
        let mut pad_bytes: i32 = 0;
        if sections[section].size() == 0 {
            warn!("Skipping empty section {}", section);
            section += 1;
            section_offset = 0;
            continue;
        }
        section_last = section as u32;
        padding[section] = 0;
        let base = mspm0_memory::FLASH_BASE_MAIN;
        let size = msp_info.main_flash_size_kb * 1024;
        let write_start_alignment: u32 = 0x00000004;
        let write_end_alignment: u32 = 0x00000004;
        let minimal_write_gap: u32 = 0xffffffff;
        debug!("Flash base: 0x{:08X}, size: 0x{:X} bytes", base, size);
        debug!(
            "Flash write alignment: start {} bytes, end {} bytes",
            write_start_alignment, write_end_alignment
        );
        while run_address + (run_size as u64) - 1 < (base as u64) + (size as u64) - 1
            && section_last + 1 < (image.sections.len() as u32)
        {
            assert!(sections[section_last as usize].base_address >= (base as u64));
            if sections[section_last as usize].base_address > (base as u64) + (size as u64) - 1 {
                break;
            }

            /* if we have multiple sections within our image,
             * flash programming could fail due to alignment issues
             * attempt to rebuild a consecutive buffer for the flash loader */
            let run_next_addr = run_address + (run_size as u64);
            let next_section_base = sections[(section_last as usize) + 1].base_address;
            if next_section_base < run_next_addr {
                error!("Sections are overlapping, cannot continue");
                return;
            }
            pad_bytes = (next_section_base - run_next_addr) as i32;
            if pad_bytes > 0 {
                debug!("Padding image section with {} bytes", pad_bytes);
            }
            padding[section_last as usize] = pad_bytes as u8;
            run_size += pad_bytes as u32;
            run_size += sections[(section_last as usize) + 1].size();
        }
        if run_address + (run_size as u64) - 1 > (base as u64) + (size as u64) - 1 {
            debug!("Truncating run size to fit within flash memory");
            run_size = ((base as u64) + (size as u64) - run_address) as u32;
            assert!(run_size > 0);
        }
        let mut padding_at_start: u32 = 0;
        if write_start_alignment != 0 || write_end_alignment != 0 {
            /* align write region according to bank requirements */
            let aligned_start =
                flash_write_align_start(run_address, base, run_size, write_start_alignment);
            padding_at_start = (run_address - aligned_start) as u32;
            if padding_at_start > 0 {
                warn!(
                    "Padding at start of write region: {} bytes",
                    padding_at_start
                );
                run_address -= padding_at_start as u64;
                run_size += padding_at_start;
            }
            let run_end = run_address + (run_size as u64) - 1;
            let aligned_end = flash_write_align_end(run_end, base, run_size, write_end_alignment);
            pad_bytes = (aligned_end - run_end) as i32;
            if pad_bytes > 0 {
                debug!("Padding at end of write region: {} bytes", pad_bytes);
                padding[section_last as usize] += pad_bytes as u8;
                run_size += pad_bytes as u32;
            }
        }
        buffer.resize(run_size as usize, 0xff);
        if padding_at_start > 0 {
            for i in 0..padding_at_start {
                buffer[i as usize] = 0xff;
            }
        }
        buffer_idx += padding_at_start;
        /* read sections to the buffer */
        while buffer_idx < run_size {
            let mut size_read: usize = 0;
            size_read = (run_size - buffer_idx) as usize;
            if size_read > ((sections[section].size() - section_offset) as usize) {
                size_read = (sections[section].size() - section_offset) as usize;
            }
            let diff = (section as isize) - 0; // sections is just an index, not a pointer difference
            let t_section_num = section;
            debug!(
                "image_read_section: section = {}, t_section_num = {}, section_offset = {}, buffer_idx = {}, size_read = {}",
                section, t_section_num, section_offset, buffer_idx, size_read
            );
            let section_data = image
                .read_section(t_section_num, section_offset, size_read as u32)
                .unwrap_or(&[]);

            let actual_size = section_data.len().min(size_read);
            buffer[buffer_idx as usize..(buffer_idx as usize) + actual_size]
                .copy_from_slice(&section_data[..actual_size]);
            size_read = actual_size;

            buffer_idx += size_read as u32;
            section_offset += size_read as u32;
            /* see if we need to pad the section */
            if padding[section] > 0 {
                for i in 0..padding[section] {
                    buffer[(buffer_idx as usize) + (i as usize)] = 0xff; // using 0xff as default_padded_value
                }
                buffer_idx += padding[section] as u32;
            }

            if section_offset >= sections[section].size() {
                let completed_idx = section;
                let progress = ((completed_idx + 1) * 100) / total_sections;
                info!(
                    "Section {}/{} written: addr=0x{:016X}, len=0x{:X} ({}%)",
                    completed_idx + 1,
                    total_sections,
                    sections[completed_idx].base_address,
                    sections[completed_idx].size(),
                    progress
                );
                section += 1;
                section_offset = 0;
            }
        }
        flash_driver_write(
            loader,
            &msp_info,
            &buffer,
            (run_address - (base as u64)) as u32,
            run_size,
        )
        .unwrap_or_else(|e| {
            error!("Flash write failed at address 0x{:08X}: {}", run_address, e);
        });
        // while run_address+run_size-1<mspm0_me
        if *written > 0 {
            *written += run_size; /* add run size to total written counter */
        }
    }
}
pub fn mspm0_flash(
    loader: &mut SerialLoader,
    msp_info: Mspm0FlashBank,
    filename: &str,
    type_string: &str,
) {
    loader.halt().unwrap_or_else(|e| {
        error!("Failed to halt target: {}", e);
    });
    let mut written: u32 = 0;

    // flash auto-erase is disabled by default
    let _auto_erase: i32 = 0;
    let _auto_unlock: bool = false;
    let image = open_image(filename, Some(type_string));
    if image.is_err() {
        error!("Failed to open image file: {}", filename);
        return;
    }
    let image = image.unwrap();
    //log the image info
    info!("Image loaded: {}", filename);
    info!(" Image type: {:?}", image.image_type);
    info!("Image base address: 0x{:08X}", image.base_address);
    info!("image start address: 0x{:08X}", image.start_address);
    info!(" Image sections: {}", image.sections.len());

    if image.sections.is_empty() {
        warn!("Image contains no data sections; skipping flash");
        return;
    }

    let flash_base = mspm0_memory::FLASH_BASE_MAIN as u64;
    let flash_end = flash_base + (msp_info.main_flash_size_kb as u64) * 1024;
    let sector_size = msp_info.sector_size as u64;
    if sector_size == 0 {
        error!("Invalid sector size 0; aborting flash");
        return;
    }

    let mut min_addr = u64::MAX;
    let mut max_addr = 0u64;
    for section in &image.sections {
        if section.size() == 0 {
            continue;
        }
        let start = section.base_address;
        let end = start + (section.size() as u64);
        if start < min_addr {
            min_addr = start;
        }
        if end > max_addr {
            max_addr = end;
        }
    }

    if min_addr == u64::MAX || max_addr <= min_addr {
        warn!("No non-empty sections detected; skipping flash");
        return;
    }

    if max_addr > flash_end {
        warn!(
            "Image end 0x{:08X} exceeds flash size; truncating erase to flash end",
            max_addr
        );
        max_addr = flash_end;
    }
    if min_addr < flash_base {
        warn!(
            "Image start 0x{:08X} lies before flash base; clamping to flash base",
            min_addr
        );
        min_addr = flash_base;
    }

    if min_addr < max_addr {
        let first_sector_offset = (min_addr - flash_base) / sector_size;
        let first_sector_addr = flash_base + first_sector_offset * sector_size;
        let last_byte = max_addr.saturating_sub(1);
        let last_sector_offset = (last_byte - flash_base) / sector_size;
        let last_sector_addr = flash_base + last_sector_offset * sector_size;

        info!(
            "Erasing flash range 0x{:08X} - 0x{:08X} (sector size {} bytes)",
            first_sector_addr as u32,
            (last_sector_addr + sector_size - 1) as u32,
            sector_size
        );

        if let Err(e) = mspm0_erase(
            loader,
            msp_info.clone(),
            first_sector_addr as u32,
            last_sector_addr as u32,
        ) {
            error!("Flash erase failed: {}", e);
            return;
        }
    }
    // for i in 0..image.num_sections {
    //     // log each section info with session session[data]
    //     info!(
    //         " Section {}: Address: 0x{:08X}, Size: 0x{:X}",
    //         i,
    //         image.sections[i as usize].base_address,
    //         image.sections[i as usize].size
    //     );
    //     info!(" Section {}: SessionData: {:?}", i, image.sections[i as usize].data);
    // }

    flash_write_unlock_verify(loader, msp_info, &image, &mut written);
}

pub fn verify_flash(
    loader: &mut SerialLoader,
    msp_info: &Mspm0FlashBank,
    filename: &str,
    type_string: &str,
) -> Result<(), String> {
    info!("Verifying flash contents against {}", filename);

    loader
        .halt()
        .map_err(|e| format!("Failed to halt target: {}", e))?;

    if msp_info.did == 0 {
        return Err("No valid device ID found".to_string());
    }

    let image = open_image(filename, Some(type_string))
        .map_err(|e| format!("Failed to open image file: {}", e))?;

    if image.sections.is_empty() {
        warn!("Image contains no sections; nothing to verify");
        return Ok(());
    }

    let mut sections: Vec<&ImageSection> = image.sections.iter().collect();
    sections.sort_by_key(|s| s.base_address);

    const CRC32: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
    let flash_base = mspm0_memory::FLASH_BASE_MAIN as u64;
    let flash_end = flash_base + (msp_info.main_flash_size_kb as u64) * 1024;

    let total_sections = sections.len();

    for (idx, section) in sections.iter().enumerate() {
        if section.data.is_empty() {
            warn!("Skipping empty section {}", idx);
            continue;
        }

        if section.base_address > (u32::MAX as u64) {
            return Err(format!(
                "Section {} base address 0x{:X} exceeds 32-bit address space",
                idx, section.base_address
            ));
        }

        let start_addr_u64 = section.base_address;
        let start_addr = start_addr_u64 as u32;
        let section_size = section.size() as usize;
        let section_end = section.base_address + (section.size() as u64);

        if section.base_address < flash_base || section_end > flash_end {
            warn!(
                "Section {} at 0x{:08X} (size 0x{:X}) lies outside main flash range; skipping",
                idx,
                start_addr,
                section.size()
            );
            continue;
        }

        let progress = ((idx + 1) * 100) / total_sections;
        info!(
            "Verifying section {}/{} at 0x{:08X} (size 0x{:X})  {}%",
            idx + 1,
            total_sections,
            start_addr,
            section.size(),
            progress
        );

        let mut expected_digest = CRC32.digest();
        expected_digest.update(&section.data);
        let expected_crc = expected_digest.finalize();

        let mut actual_digest = CRC32.digest();
        let section_end_addr = start_addr
            .checked_add(section_size as u32)
            .ok_or_else(|| format!("Section {} address range overflow", idx))?;
        let aligned_start = (start_addr as u64) & !0x3u64;
        let aligned_end = ((section_end_addr as u64) + 3) & !0x3u64;
        let mut expected_index = 0usize;
        let total_bytes = ((aligned_end - aligned_start) as u32).max(1);
        let mut bytes_read = 0u32;
        let mut last_reported = 0u32;
        const VERIFY_PROGRESS_STEP: u32 = 32;

        let mut addr = aligned_start;
        while addr < aligned_end {
            let addr_u32 = addr as u32;
            let mut word = loader
                .read_word(addr_u32)
                .map_err(|e| format!("Failed to read flash word at 0x{:08X}: {}", addr_u32, e))?;
            //change to big-endian byte order
            word = word.to_be();
            debug!("Read word 0x{:08X} from address 0x{:08X}", word, addr_u32);
            bytes_read = bytes_read.saturating_add(4);
            let effective_bytes = bytes_read.min(total_bytes);
            if effective_bytes.saturating_sub(last_reported) >= VERIFY_PROGRESS_STEP
                || effective_bytes >= total_bytes
            {
                let progress_pct = (effective_bytes * 100) / total_bytes;
                info!(
                    " Verifying flash: {}/{} bytes ({}%)",
                    effective_bytes, total_bytes, progress_pct
                );
                last_reported = effective_bytes;
            }

            let word_bytes = word.to_be_bytes();

            for byte_offset in 0..4 {
                if expected_index >= section_size {
                    break;
                }
                let current_addr = addr + (byte_offset as u64);
                if current_addr < start_addr_u64 || current_addr >= (section_end_addr as u64) {
                    continue;
                }

                let actual_byte = word_bytes[byte_offset as usize];
                let expected_byte = section.data[expected_index];

                if actual_byte != expected_byte {
                    let failing_addr = current_addr as u32;
                    error!(
                        "Verification mismatch at 0x{:08X}: expected 0x{:02X}, got 0x{:02X}",
                        failing_addr, expected_byte, actual_byte
                    );
                    return Err(format!(
                        "Verification failed at address 0x{:08X}: expected 0x{:02X}, got 0x{:02X}",
                        failing_addr, expected_byte, actual_byte
                    ));
                }

                actual_digest.update(&[actual_byte]);
                expected_index += 1;
            }

            addr += 4;
        }

        debug_assert_eq!(expected_index, section_size);

        let actual_crc = actual_digest.finalize();
        if actual_crc != expected_crc {
            error!(
                "CRC mismatch for section {} at 0x{:08X}: expected 0x{:08X}, got 0x{:08X}",
                idx, start_addr, expected_crc, actual_crc
            );
            return Err(format!(
                "CRC mismatch for section {} at 0x{:08X}: expected 0x{:08X}, got 0x{:08X}",
                idx, start_addr, expected_crc, actual_crc
            ));
        }

        debug!(
            "Section {} verified: addr=0x{:08X}, len=0x{:X}, crc=0x{:08X}",
            idx,
            start_addr,
            section.size(),
            actual_crc
        );
    }

    info!("verification successful");
    Ok(())
}
