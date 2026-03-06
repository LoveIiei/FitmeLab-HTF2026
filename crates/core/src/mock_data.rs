use chrono::Utc;
use uuid::Uuid;

use crate::models::*;

// =====================================================================
// RESTORED ORIGINAL API (Fixes the compilation errors)
// =====================================================================

pub fn create_company() -> Company {
    Company {
        name: "Precision AutoTech GmbH".into(),
        country: "Germany".into(),
        industry: "Automotive Parts".into(),
        revenue_eur: 85_000_000.0,
        risk_appetite: RiskAppetite::Low,
        critical_product_lines: vec![
            "Advanced Driver Assistance ECUs".into(),
            "Electric Power Steering Controllers".into(),
            "Battery Management Systems".into(),
        ],
    }
}

pub fn create_suppliers() -> Vec<Supplier> {
    create_suppliers_all()
}

pub fn create_inventory() -> Vec<InventoryItem> {
    create_inventory_all()
}

// =====================================================================
// TEAMMATE's NEW DATA
// =====================================================================

// Companies
pub fn create_companies() -> Vec<Company> {
    vec![
        Company {
            name: "Precision AutoTech GmbH".into(),
            country: "Germany".into(),
            industry: "Automotive Parts".into(),
            revenue_eur: 85_000_000.0,
            risk_appetite: RiskAppetite::Low,
            critical_product_lines: vec![
                "Advanced Driver Assistance ECUs".into(),
                "Electric Power Steering Controllers".into(),
                "Battery Management Systems".into(),
            ],
        },
        Company {
            name: "Penang Motion Controls Sdn Bhd".into(),
            country: "Malaysia".into(),
            industry: "Industrial Electronics / Motion Control".into(),
            revenue_eur: 42_000_000.0,
            risk_appetite: RiskAppetite::Low,
            critical_product_lines: vec![
                "Servo Drive Controllers".into(),
                "Industrial IoT Gateways".into(),
                "Factory Automation Sensor Hubs".into(),
            ],
        },
    ]
}

// Suppliers — Germany
pub fn create_suppliers_germany() -> Vec<Supplier> {
    vec![
        Supplier {
            id: "SUP-001".into(),
            name: "ShenZhen MicroElec Co.".into(),
            country: "China".into(),
            components: vec!["MCU-3200".into(), "ASIC-700".into(), "CAN-FD-TRX-9".into()],
            lead_time_days: 45,
            contract_type: "Annual with 90-day notice".into(),
            reliability_score: 0.87,
            is_sole_source: true,
            shipping_routes: vec![
                ShippingRoute {
                    description: "Shenzhen → Red Sea → Suez → Rotterdam → Stuttgart".into(),
                    waypoints: vec![
                        "South China Sea".into(),
                        "Indian Ocean".into(),
                        "Red Sea".into(),
                        "Suez Canal".into(),
                        "Mediterranean".into(),
                        "North Sea".into(),
                    ],
                    transit_days: 28,
                    cost_factor: 1.00,
                },
                ShippingRoute {
                    description: "Shenzhen → Singapore → Cape of Good Hope → Antwerp → Stuttgart"
                        .into(),
                    waypoints: vec![
                        "South China Sea".into(),
                        "Strait of Malacca".into(),
                        "Indian Ocean".into(),
                        "Cape of Good Hope".into(),
                        "English Channel".into(),
                    ],
                    transit_days: 40,
                    cost_factor: 1.28,
                },
                ShippingRoute {
                    description: "Shenzhen → Frankfurt (air) → Stuttgart (truck)".into(),
                    waypoints: vec!["Air freight".into(), "Germany".into()],
                    transit_days: 6,
                    cost_factor: 2.10,
                },
            ],
        },
        Supplier {
            id: "SUP-002".into(),
            name: "Taiwan Semi Supply Ltd.".into(),
            country: "Taiwan".into(),
            components: vec!["PWR-IC-500".into(), "MOSFET-200N".into(), "PMIC-112".into()],
            lead_time_days: 35,
            contract_type: "Multi-year framework".into(),
            reliability_score: 0.93,
            is_sole_source: false,
            shipping_routes: vec![
                ShippingRoute {
                    description: "Kaohsiung → Red Sea → Suez → Rotterdam → Stuttgart".into(),
                    waypoints: vec![
                        "South China Sea".into(),
                        "Indian Ocean".into(),
                        "Red Sea".into(),
                        "Suez Canal".into(),
                        "Mediterranean".into(),
                        "North Sea".into(),
                    ],
                    transit_days: 30,
                    cost_factor: 1.00,
                },
                ShippingRoute {
                    description: "Taipei → Frankfurt (air) → Stuttgart".into(),
                    waypoints: vec!["Air freight".into(), "Germany".into()],
                    transit_days: 5,
                    cost_factor: 2.20,
                },
            ],
        },
        Supplier {
            id: "SUP-003".into(),
            name: "Bratislava Electronics s.r.o.".into(),
            country: "Slovakia".into(),
            components: vec!["PCB-ASM-100".into(), "PCB-ASM-200".into()],
            lead_time_days: 10,
            contract_type: "Spot + framework".into(),
            reliability_score: 0.91,
            is_sole_source: false,
            shipping_routes: vec![ShippingRoute {
                description: "Bratislava → Vienna → Stuttgart (road freight)".into(),
                waypoints: vec!["Central Europe".into()],
                transit_days: 3,
                cost_factor: 1.0,
            }],
        },
        Supplier {
            id: "SUP-004".into(),
            name: "Seoul Precision Chips Inc.".into(),
            country: "South Korea".into(),
            components: vec!["MEMS-ACC-50".into(), "MEMS-GYRO-30".into()],
            lead_time_days: 40,
            contract_type: "Annual contract".into(),
            reliability_score: 0.90,
            is_sole_source: true,
            shipping_routes: vec![ShippingRoute {
                description: "Busan → Red Sea → Suez → Rotterdam → Stuttgart".into(),
                waypoints: vec![
                    "East China Sea".into(),
                    "Indian Ocean".into(),
                    "Red Sea".into(),
                    "Suez Canal".into(),
                    "Mediterranean".into(),
                    "North Sea".into(),
                ],
                transit_days: 32,
                cost_factor: 1.0,
            }],
        },
    ]
}

// Suppliers — Malaysia
pub fn create_suppliers_malaysia() -> Vec<Supplier> {
    vec![
        Supplier {
            id: "SUP-US-001".into(),
            name: "Pacific Signal Components Inc.".into(),
            country: "United States".into(),
            components: vec!["FPGA-IND-9".into(), "ETH-PHY-1G-A".into()],
            lead_time_days: 30,
            contract_type: "Annual with allocation terms".into(),
            reliability_score: 0.93,
            is_sole_source: true,
            shipping_routes: vec![ShippingRoute {
                description: "Los Angeles → Pacific Ocean → Port Klang → Penang".into(),
                waypoints: vec![
                    "Pacific Ocean".into(),
                    "Strait of Malacca".into(),
                    "Port Klang".into(),
                ],
                transit_days: 22,
                cost_factor: 2.3,
            }],
        },
        Supplier {
            id: "SUP-MY-002".into(),
            name: "Johor Connectors Manufacturing".into(),
            country: "Malaysia".into(),
            components: vec!["CONN-M12-08".into(), "CONN-RJ45-IND".into()],
            lead_time_days: 12,
            contract_type: "Framework + monthly call-offs".into(),
            reliability_score: 0.94,
            is_sole_source: false,
            shipping_routes: vec![ShippingRoute {
                description: "Johor → Penang (road freight)".into(),
                waypoints: vec!["Malaysia".into()],
                transit_days: 2,
                cost_factor: 1.2,
            }],
        },
        Supplier {
            id: "SUP-CN-003".into(),
            name: "Suzhou Power Modules Co.".into(),
            country: "China".into(),
            components: vec!["IGBT-MOD-75A".into(), "DRV-GATE-22".into()],
            lead_time_days: 40,
            contract_type: "Annual contract".into(),
            reliability_score: 0.86,
            is_sole_source: false,
            shipping_routes: vec![ShippingRoute {
                description: "Shanghai → South China Sea → Port Klang → Penang".into(),
                waypoints: vec![
                    "South China Sea".into(),
                    "Strait of Malacca".into(),
                    "Port Klang".into(),
                ],
                transit_days: 12,
                cost_factor: 1.4,
            }],
        },
        Supplier {
            id: "SUP-TW-004".into(),
            name: "Taichung Sensor Foundry".into(),
            country: "Taiwan".into(),
            components: vec!["SENS-TEMP-PT1000".into(), "SENS-HALL-IND".into()],
            lead_time_days: 35,
            contract_type: "Multi-year framework".into(),
            reliability_score: 0.91,
            is_sole_source: false,
            shipping_routes: vec![ShippingRoute {
                description: "Kaohsiung → South China Sea → Port Klang → Penang".into(),
                waypoints: vec![
                    "South China Sea".into(),
                    "Strait of Malacca".into(),
                    "Port Klang".into(),
                ],
                transit_days: 14,
                cost_factor: 1.0,
            }],
        },
    ]
}

pub fn create_suppliers_all() -> Vec<Supplier> {
    let mut v = vec![];
    v.extend(create_suppliers_germany());
    v.extend(create_suppliers_malaysia());
    v
}

// Inventory — Germany
pub fn create_inventory_germany() -> Vec<InventoryItem> {
    vec![
        InventoryItem {
            component_id: "MCU-3200".into(),
            component_name: "Automotive Microcontroller MCU-3200".into(),
            current_stock: 3000,
            daily_consumption: 100,
            safety_stock_days: 14,
            unit_cost_eur: 12.50,
            supplier_ids: vec!["SUP-001".into()],
        },
        InventoryItem {
            component_id: "ASIC-700".into(),
            component_name: "Application-Specific IC ASIC-700".into(),
            current_stock: 2000,
            daily_consumption: 50,
            safety_stock_days: 14,
            unit_cost_eur: 28.00,
            supplier_ids: vec!["SUP-001".into()],
        },
        InventoryItem {
            component_id: "PWR-IC-500".into(),
            component_name: "Power Management IC PWR-IC-500".into(),
            current_stock: 5000,
            daily_consumption: 80,
            safety_stock_days: 14,
            unit_cost_eur: 4.20,
            supplier_ids: vec!["SUP-002".into()],
        },
        InventoryItem {
            component_id: "MOSFET-200N".into(),
            component_name: "N-Channel MOSFET 200V".into(),
            current_stock: 8000,
            daily_consumption: 120,
            safety_stock_days: 14,
            unit_cost_eur: 1.80,
            supplier_ids: vec!["SUP-002".into()],
        },
        InventoryItem {
            component_id: "PCB-ASM-100".into(),
            component_name: "PCB Assembly Type 100".into(),
            current_stock: 1500,
            daily_consumption: 60,
            safety_stock_days: 7,
            unit_cost_eur: 35.00,
            supplier_ids: vec!["SUP-003".into()],
        },
        InventoryItem {
            component_id: "PCB-ASM-200".into(),
            component_name: "PCB Assembly Type 200".into(),
            current_stock: 1200,
            daily_consumption: 40,
            safety_stock_days: 7,
            unit_cost_eur: 42.00,
            supplier_ids: vec!["SUP-003".into()],
        },
        InventoryItem {
            component_id: "MEMS-ACC-50".into(),
            component_name: "MEMS Accelerometer 50g".into(),
            current_stock: 4000,
            daily_consumption: 70,
            safety_stock_days: 14,
            unit_cost_eur: 8.50,
            supplier_ids: vec!["SUP-004".into()],
        },
        InventoryItem {
            component_id: "MEMS-GYRO-30".into(),
            component_name: "MEMS Gyroscope 30°/s".into(),
            current_stock: 3500,
            daily_consumption: 60,
            safety_stock_days: 14,
            unit_cost_eur: 9.20,
            supplier_ids: vec!["SUP-004".into()],
        },
    ]
}

// Inventory — Malaysia
pub fn create_inventory_malaysia() -> Vec<InventoryItem> {
    vec![
        InventoryItem {
            component_id: "FPGA-IND-9".into(),
            component_name: "Industrial FPGA - FPGA-IND-9".into(),
            current_stock: 800,
            daily_consumption: 18,
            safety_stock_days: 21,
            unit_cost_eur: 110.00,
            supplier_ids: vec!["SUP-US-001".into()],
        },
        InventoryItem {
            component_id: "ETH-PHY-1G-A".into(),
            component_name: "Industrial Ethernet PHY 1G".into(),
            current_stock: 1600,
            daily_consumption: 35,
            safety_stock_days: 21,
            unit_cost_eur: 6.80,
            supplier_ids: vec!["SUP-US-001".into()],
        },
        InventoryItem {
            component_id: "IGBT-MOD-75A".into(),
            component_name: "IGBT Power Module 75A".into(),
            current_stock: 1200,
            daily_consumption: 22,
            safety_stock_days: 14,
            unit_cost_eur: 48.00,
            supplier_ids: vec!["SUP-CN-003".into()],
        },
        InventoryItem {
            component_id: "DRV-GATE-22".into(),
            component_name: "Gate Driver IC DRV-GATE-22".into(),
            current_stock: 3000,
            daily_consumption: 60,
            safety_stock_days: 14,
            unit_cost_eur: 2.40,
            supplier_ids: vec!["SUP-CN-003".into()],
        },
        InventoryItem {
            component_id: "CONN-M12-08".into(),
            component_name: "M12 Industrial Connector (8-pin)".into(),
            current_stock: 5000,
            daily_consumption: 120,
            safety_stock_days: 10,
            unit_cost_eur: 1.15,
            supplier_ids: vec!["SUP-MY-002".into()],
        },
        InventoryItem {
            component_id: "SENS-HALL-IND".into(),
            component_name: "Industrial Hall Sensor".into(),
            current_stock: 2200,
            daily_consumption: 55,
            safety_stock_days: 14,
            unit_cost_eur: 3.30,
            supplier_ids: vec!["SUP-TW-004".into()],
        },
    ]
}

pub fn create_inventory_all() -> Vec<InventoryItem> {
    let mut v = vec![];
    v.extend(create_inventory_germany());
    v.extend(create_inventory_malaysia());
    v
}

// Existing disruptions
pub fn create_taiwan_strait_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Taiwan Strait Military Exercises - PRC Naval Blockade Risk".into(),
        disruption_type: DisruptionType::Geopolitical,
        affected_regions: vec![
            "Taiwan Strait".into(),
            "East China Sea".into(),
            "South China Sea".into(),
        ],
        severity: Severity::Critical,
        detected_at: Utc::now(),
        source: "Geopolitical Intelligence Feed".into(),
        raw_signal: "PRC military exercises announced around Taiwan Strait. \
            Shipping insurers suspend coverage for East China Sea crossings. \
            Taiwan Semi Supply Ltd. (SUP-002) primary shipping lanes affected — \
            Power IC PWR-IC-500 and MOSFET-200N components sourced from Taiwan at risk. \
            Alternative routing via Pacific adds 12-18 days and 35% cost increase. \
            Estimated duration: 2-4 weeks minimum, escalation risk high."
            .into(),
    }
}

pub fn create_rotterdam_strike_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Port of Rotterdam Dock Workers Strike - All Terminals Suspended".into(),
        disruption_type: DisruptionType::Logistics,
        affected_regions: vec!["Port of Rotterdam".into(), "North Sea".into(), "Rhine Delta".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "European Logistics Monitor".into(),
        raw_signal: "Dock workers union at Port of Rotterdam has called indefinite strike action. \
            All sea-freight terminals suspended operations as of 06:00 CET. \
            SUP-001 (ShenZhen MicroElec — MCU-3200, ASIC-700), \
            SUP-002 (Taiwan Semi Supply — PWR-IC-500, MOSFET-200N), and \
            SUP-004 (Seoul Precision Chips — MEMS sensors) all terminate at Rotterdam. \
            Union estimates 4-week duration. Alternative ports (Hamburg, Antwerp) already at capacity. \
            Inland diversion via rail being explored but adds 5-7 days."
            .into(),
    }
}

pub fn create_korea_earthquake_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Korean Peninsula 6.8M Earthquake - Busan Port Infrastructure Damage".into(),
        disruption_type: DisruptionType::NaturalDisaster,
        affected_regions: vec!["Korean Peninsula".into(), "Busan".into(), "East Sea".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "Seismic Event Monitor".into(),
        raw_signal: "6.8 magnitude earthquake struck South Korea at 03:47 KST. \
            Busan port infrastructure significantly damaged — crane foundations cracked, \
            berth 3 and 5 closed for structural inspection. \
            Seoul Precision Chips Inc. (SUP-004) is sole-source supplier for \
            MEMS-ACC-50 accelerometers and MEMS-GYRO-30 gyroscopes. \
            Port authority estimates 3-4 week closure for emergency repairs. \
            MEMS sensor inventory critically impacted — no qualified alternative supplier qualified."
            .into(),
    }
}

pub fn create_supplier_insolvency_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "ShenZhen MicroElec Insolvency - Creditor Filing, Assets Frozen Immediately".into(),
        disruption_type: DisruptionType::SupplierFailure,
        affected_regions: vec!["ShenZhen MicroElec".into(), "China".into()],
        severity: Severity::Critical,
        detected_at: Utc::now(),
        source: "Supplier Risk Intelligence".into(),
        raw_signal: "ShenZhen MicroElec Co. (SUP-001) has filed for creditor protection under \
            Chinese insolvency law. All company assets frozen by Shenzhen regulatory authority. \
            All outbound shipments halted immediately with no notice period. \
            MCU-3200 (automotive microcontroller) and ASIC-700 are sole-sourced from SUP-001 \
            with no qualified alternative suppliers. \
            Current MCU-3200 stock: 3,000 units (30 days at current consumption). \
            Production stoppage risk immediate upon stock depletion."
            .into(),
    }
}

pub fn create_red_sea_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Red Sea Shipping Route Closure - Houthi Attacks on Commercial Vessels".into(),
        disruption_type: DisruptionType::Geopolitical,
        affected_regions: vec![
            "Red Sea".into(),
            "Suez Canal".into(),
            "Bab el-Mandeb Strait".into(),
        ],
        severity: Severity::Critical,
        detected_at: Utc::now(),
        source: "Maritime Intelligence Feed".into(),
        raw_signal:
            "Multiple commercial vessels attacked in the Red Sea and Bab el-Mandeb Strait. \
            Major shipping lines (Maersk, MSC, Hapag-Lloyd) suspending Red Sea transits. \
            Insurance premiums for Red Sea passage increased 10x. \
            Alternative routing via Cape of Good Hope adds 10-14 days and ~30% fuel cost increase. \
            Estimated duration: 3-6 months minimum based on geopolitical analysis."
                .into(),
    }
}

pub fn create_eu_tariff_cost_increase_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "EU Tariff Hike on Imported Electronics Components - Landed Cost Spike".into(),
        disruption_type: DisruptionType::Geopolitical,
        affected_regions: vec!["European Union".into(), "Germany".into(), "China".into(), "Taiwan".into(), "South Korea".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "Trade Policy Monitor".into(),
        raw_signal: "EU authorities announced an immediate tariff increase on a subset of imported electronics components \
            used in automotive ECUs (selected HS codes). Precision AutoTech GmbH sources MCU-3200 / ASIC-700 (SUP-001), \
            power ICs (SUP-002), and MEMS sensors (SUP-004). \
            Estimated landed cost increase: +12% to +25% depending on origin and documentation. \
            Impact is meaningful but Germany OEM contracts may allow partial price pass-through; operational risk is moderate \
            compared to outright supply stops."
            .into(),
    }
}

pub fn create_middle_east_airspace_closure_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Middle East Airspace Closure - Asia→Europe Air Freight Corridor Disrupted".into(),
        disruption_type: DisruptionType::Logistics,
        affected_regions: vec!["Middle East Air Corridor".into(), "Europe".into(), "Germany".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "Air Cargo Operations Center".into(),
        raw_signal: "Multiple Middle Eastern countries temporarily closed airspace due to regional escalation. \
            Asia→Europe cargo flights re-route north (Central Asia) or south (Africa), adding +3 to +6 hours and \
            triggering payload limits and rate spikes (+40–70%). \
            Precision AutoTech uses air freight primarily as an expedite option; disruption weakens the last-resort \
            mitigation against line-stop events, but baseline supply still flows via ocean unless combined with other shocks."
            .into(),
    }
}

pub fn create_europe_china_sanctions_decoupling_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "EU-China Economic Decoupling - Sanctions Screening + Tariff Escalation".into(),
        disruption_type: DisruptionType::Geopolitical,
        affected_regions: vec!["European Union".into(), "Germany".into(), "China".into()],
        severity: Severity::Critical,
        detected_at: Utc::now(),
        source: "Compliance & Sanctions Intelligence".into(),
        raw_signal: "EU issued a new sanctions/compliance package expanding transaction screening, end-use checks, \
            and documentation requirements on selected Chinese entities and sensitive automotive electronics. \
            SUP-001 exposure increases: higher chance of customs holds, delayed clearance, and forced supplier substitution. \
            Even without a full ban, compliance friction + tariff escalation can create unpredictable lead time variability \
            (a major risk for tight ECU production schedules)."
            .into(),
    }
}

pub fn create_climate_logistics_barrier_europe_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Extreme Flooding in Central Europe - Inland Rail/Road Logistics Disrupted".into(),
        disruption_type: DisruptionType::NaturalDisaster,
        affected_regions: vec!["Central Europe".into(), "Germany".into(), "Rhine Corridor".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "Climate & Infrastructure Risk Feed".into(),
        raw_signal: "Severe rainfall triggered flooding across Central European logistics corridors. \
            Rail washouts and highway closures delay inbound shipments even after ocean cargo arrives at EU ports. \
            SUP-003 PCB assemblies move by road freight and face 5-12 day delays. \
            Impact is serious but geographically bounded and often recovers faster than geopolitical route closures."
            .into(),
    }
}

pub fn create_us_upstream_cost_shock_malaysia_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "US Upstream Tariff/Export Compliance Shock - Malaysia Import Costs and Lead Times Rise".into(),
        disruption_type: DisruptionType::Geopolitical,
        affected_regions: vec!["United States".into(), "Malaysia".into(), "Pacific Ocean".into(), "Strait of Malacca".into()],
        severity: Severity::Critical,
        detected_at: Utc::now(),
        source: "Trade & Export Controls Monitor".into(),
        raw_signal: "Pacific Signal Components (SUP-US-001) notified new export compliance steps and pricing revisions \
            tied to tariffs/surcharges and constrained allocations. \
            Affected parts: FPGA-IND-9 and ETH-PHY-1G-A (both currently sole-sourced for Penang Motion Controls). \
            Unit price increase: +15% immediate; lead time risk: 30 → 45+ days during re-licensing checks."
            .into(),
    }
}

pub fn create_supplier_bankruptcy_malaysia_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Regional Supplier Bankruptcy - Malaysia Connector Supplier Insolvency".into(),
        disruption_type: DisruptionType::SupplierFailure,
        affected_regions: vec!["Malaysia".into(), "Johor".into(), "Penang".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "Supplier Risk Intelligence".into(),
        raw_signal: "Johor Connectors Manufacturing (SUP-MY-002) entered insolvency proceedings after a major customer default. \
            Credit lines frozen; partial shipment stoppages reported. \
            Affected components: CONN-M12-08 / CONN-RJ45-IND used across servo drives and sensor hubs. \
            Qualification of alternates not completed; short safety-stock (10 days) raises near-term service risk."
            .into(),
    }
}

pub fn create_malacca_shipping_disruption_malaysia_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Strait of Malacca Congestion - Port Klang Backlog Extends Transit Times".into(),
        disruption_type: DisruptionType::Logistics,
        affected_regions: vec!["Strait of Malacca".into(), "Port Klang".into(), "South China Sea".into(), "Malaysia".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "Regional Maritime Logistics Monitor".into(),
        raw_signal: "Port Klang yard congestion and vessel bunching increased container dwell time (3 → 9–12 days). \
            China (SUP-CN-003) and Taiwan (SUP-TW-004) imports route through Port Klang, delaying IGBT modules and sensors. \
            This tends to be more disruptive for Malaysia operations than Germany because it affects the main national \
            import hub feeding Penang, while Germany can sometimes divert to alternative EU ports/rail corridors (with cost)."
            .into(),
    }
}

pub fn create_monsoon_flood_malaysia_disruption() -> Disruption {
    Disruption {
        id: Uuid::new_v4().to_string(),
        title: "Monsoon Flooding in Northern Malaysia - Road Freight Disruptions and Warehouse Constraints".into(),
        disruption_type: DisruptionType::NaturalDisaster,
        affected_regions: vec!["Northern Malaysia".into(), "Penang".into(), "Kedah".into()],
        severity: Severity::High,
        detected_at: Utc::now(),
        source: "Weather & Infrastructure Alert".into(),
        raw_signal: "Seasonal monsoon flooding caused road closures, power outages, and reduced logistics hub hours \
            across Northern Malaysia. Inbound trucking schedules disrupted and outbound deliveries delayed. \
            Penang Motion Controls is directly exposed because production and distribution are concentrated in Penang; \
            disruption reduces both inbound and outbound capacity simultaneously."
            .into(),
    }
}

