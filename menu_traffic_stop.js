function menuTrafficStop() {
    return [
        {
            icon: `<i class="fa-solid fa-bullhorn"></i>`,
            name: 'Pull over to the side of the road',
            actions: [{ send: "/m Pull over to the side of the road in a safe place" }],
        },
        {
            icon: `<i class="fa-solid fa-bullhorn"></i>`,
            name: 'Engine off, remain seated',
            actions: [{ send: "/m Engine off, remain seated." }],
        },
        {
            icon: `<i class="fa-solid fa-spray-can"></i>`,
            name: "Vehicle Colour",
            description: settings.traffic_stop_colour ?? "",
            menu: colours("traffic_stop_colour"),
        },
        {
            icon: '<i class="fa-solid fa-location-crosshairs"></i>',
            name: "Location",
            description: settings.traffic_stop_location ?? "",
            menu: locations("traffic_stop_location"),
        },
        {
            icon: `<i class="fa-solid fa-keyboard"></i>`,
            name: "MDC Import",
            actions: [{ mdc: ["traffic_stop_ro", "traffic_stop_vehicle", "traffic_stop_plate", "traffic_stop_vin", "traffic_stop_ro_number"] }],
        },
        {
            icon: `<i class="fa-solid fa-microphone"></i>`,
            name: "Radio Call (10-55)",
            actions: [
                {
                    required: [
                        "active_callsign",
                        "traffic_stop_colour",
                        "traffic_stop_location",
                        "traffic_stop_ro",
                        "traffic_stop_vehicle",
                    ],
                },
                {
                    send: `/rlow ${settings.active_callsign} to dispatch, 10-55 of a ${settings.traffic_stop_colour} ${settings.traffic_stop_vehicle}, RO is ${settings.traffic_stop_ro.replace('_', ' ')}, code 4 code 6 on ${settings.traffic_stop_location}`,
                },
            ],
        },
        {
            icon: `<i class="fa-solid fa-keyboard"></i>`,
            name: 'Enter details into MDC',
            actions: [{
                send: `/me opens the MDC, enters the drivers name, and begins to print a ticket`,
            },],
        },
        {
            icon: `<i class="fa-solid fa-person"></i>`,
            name: "ID of the driver",
            description: settings.traffic_stop_id ?? "",
            actions: [{ setting: "traffic_stop_id" }],
        },
        {
            icon: '<i class="fa-solid fa-ticket"></i>',
            name: "Citation to issue",
            description: settings.traffic_stop_citation ?? "",
            menu: [
                {
                    icon: 'WARN',
                    name: "Verbal Warning",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'Verbal Warning' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC01',
                    name: "Speeding 1st Degree",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC01 - Speeding 1st Degree' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC02',
                    name: "Speeding 2nd Degree",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC02 - Speeding 2nd Degree' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC03',
                    name: "Speeding 3rd Degree",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC03 - Speeding 3rd Degree' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC04',
                    name: "Illegal Parking",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC04 - Illegal Parking' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC05',
                    name: "Improper Traffic Maneuvers",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC05 - Improper Traffic Maneuvers' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC06',
                    name: "Following or Impeding Emergency Response",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC06 - Following or Impeding Emergency Response' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC07',
                    name: "Operating a Vehicle Without A License On Your Person",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC07 - Operating a Vehicle Without A License On Your Person' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC08',
                    name: "Negligent Operation of a Road or Marine Vehicle",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC08 - Negligent Operation of a Road or Marine Vehicle' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC09',
                    name: "Blocking Intersection",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC09 - Blocking Intersection' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC10',
                    name: "Unroadworthy Vehicle",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC10 - Unroadworthy Vehicle' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC11',
                    name: "Failure to Pay a Toll",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC11 - Failure to Pay a Toll' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC12',
                    name: "Operating an Unregistered Vehicle",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC12 - Operating an Unregistered Vehicle' } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: 'VC13',
                    name: "Disruptive Impeding or Blocking Travel",
                    actions: [
                        { set: { setting: 'traffic_stop_citation', value: 'VC13 - Disruptive Impeding or Blocking Travel' } },
                        { navigate: 'back' }
                    ]
                },
            ],
        },
        {
            icon: '<i class="fa-solid fa-circle-xmark"></i>',
            name: `Apply demerit if applicable`,
            description: settings.traffic_stop_apply_demerit ? 'Yes' : 'No',
            menu: [
                {
                    icon: '<i class="fa-solid fa-check"></i>',
                    name: "Yes",
                    actions: [
                        { set: { setting: 'traffic_stop_apply_demerit', value: true } },
                        { navigate: 'back' }
                    ]
                },
                {
                    icon: '<i class="fa-solid fa-times"></i>',
                    name: "No",
                    actions: [
                        { set: { setting: 'traffic_stop_apply_demerit', value: false } },
                        { navigate: 'back' }
                    ]
                }
            ],
        },
        {
            icon: '<i class="fa-regular fa-circle-xmark"></i>',
            name: "Current number of demerits",
            description: settings.traffic_stop_demerits ?? "",
            actions: [{ setting: "traffic_stop_demerits" }],
        },
        {
            icon: '<i class="fa-solid fa-print"></i>',
            name: "Print ticket and issue punishment",
            actions: [
                {
                    required: [
                        "traffic_stop_id",
                        "traffic_stop_citation",
                        "traffic_stop_demerits",
                    ],
                },
                { send: `/do Printing...` },
                { delay: 850 },
                {
                    send: `/ticket ${settings.traffic_stop_id} ${citations.find(
                        (c) => c.name === settings.traffic_stop_citation
                    ).fine
                        } ${settings.traffic_stop_citation}`,
                },
                { delay: 850 },
                {
                    send:
                        settings.traffic_stop_apply_demerit && citations.find(
                            (c) => c.name === settings.traffic_stop_citation
                        ).demerit > 0
                            ? `/warndriver ${settings.traffic_stop_id}`
                            : ``,
                },
                { delay: 850 },
                {
                    send:
                        settings.traffic_stop_apply_demerit && citations.find(
                            (c) => c.name === settings.traffic_stop_citation
                        ).demerit > 0 &&
                            (parseInt(settings.traffic_stop_demerits) + 1) %
                            citations.find(
                                (c) => c.name === settings.traffic_stop_citation
                            ).demerit ===
                            0
                            ? `/suspendlicense ${settings.traffic_stop_id} driver 1`
                            : ``,
                },
                { delay: 1500 },
                { send: `/do Printed...` },
                { delay: 1500 },
                { send: `/me takes the ticket from the printer` },
                { delay: 150 },
                { set: { setting: "traffic_stop_id", value: null } },
            ],
        },
        {
            icon: '<i class="fa-solid fa-hand"></i>',
            name: "Hand ticket to driver",
            actions: [
                {
                    required: ["traffic_stop_citation"],
                },
                { send: `/me hands the ticket to the driver` },
                { delay: 1500 },
                { send: `/do The ticket would read:` },
                { delay: 1500 },
                {
                    send: `/do Citation: ${settings.traffic_stop_citation} - $${citations.find(
                        (c) => c.name === settings.traffic_stop_citation
                    ).fine
                        }`,
                },
            ],
        },
        {
            icon: `<i class="fa-solid fa-microphone"></i>`,
            name: "Radio Call (10-99)",
            actions: [
                {
                    required: [
                        "active_callsign",
                        "traffic_stop_location",
                    ],
                },
                {
                    send: `/rlow ${settings.active_callsign} to dispatch, show previous 10-55 as 10-99, 10-8 on ${settings.traffic_stop_location}`,
                },
            ],
        },
        {
            icon: `<i class="fa-solid fa-keyboard"></i>`,
            name: "Report",
            menu: [
                {
                    icon: `<i class="fa-solid fa-keyboard"></i>`,
                    name: "MDC Import",
                    actions: [{ mdc: ["traffic_stop_ro", "traffic_stop_vehicle", "traffic_stop_plate", "traffic_stop_vin", "traffic_stop_ro_number"] }],
                },
                {
                    icon: `<i class="fa-solid fa-car"></i>`,
                    name: "Vehicle Model",
                    description: settings.traffic_stop_vehicle ?? "",
                    actions: [{ setting: "traffic_stop_vehicle" }],
                },
                {
                    icon: '<i class="fa-solid id-card-clip"></i>',
                    name: "License Plate",
                    description: settings.traffic_stop_plate ?? "",
                    actions: [{ setting: "traffic_stop_plate" }],
                },
                {
                    icon: '<i class="fa-solid fa-barcode"></i>',
                    name: "VIN",
                    description: settings.traffic_stop_vin ?? "",
                    actions: [{ setting: "traffic_stop_vin" }],
                },
                {
                    icon: '<i class="fa-solid fa-address-card"></i>',
                    name: "Registered Owner",
                    description: settings.traffic_stop_ro ?? "",
                    actions: [{ setting: "traffic_stop_ro" }],
                },
                {
                    icon: '<i class="fa-solid fa-phone"></i>',
                    name: "Registered Owner Number",
                    description: settings.traffic_stop_ro_number ?? "",
                    actions: [{ setting: "traffic_stop_ro_number" }],
                },
                {
                    icon: `<i class="fa-solid fa-spray-can"></i>`,
                    name: "Vehicle Colour",
                    description: settings.traffic_stop_colour ?? "",
                    menu: colours("traffic_stop_colour"),
                },
                {
                    icon: `<i class="fa-solid fa-people"></i>`,
                    name: "Number of Occupants",
                    description: settings.traffic_stop_occupants ?? "",
                    menu: [
                        {
                            icon: '<i class="fa-solid fa-people"></i>',
                            name: "1",
                            actions: [
                                {
                                    set: {
                                        setting: "traffic_stop_occupants",
                                        value: 1,
                                    },
                                },
                                { navigate: "back" },
                            ],
                        },
                        {
                            icon: '<i class="fa-solid fa-people"></i>',
                            name: "2",
                            actions: [
                                {
                                    set: {
                                        setting: "traffic_stop_occupants",
                                        value: 2,
                                    },
                                },
                                { navigate: "back" },
                            ],
                        },
                        {
                            icon: '<i class="fa-solid fa-people"></i>',
                            name: "3",
                            actions: [
                                {
                                    set: {
                                        setting: "traffic_stop_occupants",
                                        value: 3,
                                    },
                                },
                                { navigate: "back" },
                            ],
                        },
                        {
                            icon: '<i class="fa-solid fa-people"></i>',
                            name: "4",
                            actions: [
                                {
                                    set: {
                                        setting: "traffic_stop_occupants",
                                        value: 4,
                                    },
                                },
                                { navigate: "back" },
                            ],
                        },
                        {
                            icon: '<i class="fa-solid fa-people"></i>',
                            name: "Custom",
                            actions: [
                                { setting: "traffic_stop_occupants" },
                                { navigate: "back" },
                            ],
                        },
                    ],
                },
                {
                    icon: '<i class="fa-solid fa-location-crosshairs"></i>',
                    name: "Location",
                    description: settings.traffic_stop_location ?? "",
                    menu: locations("traffic_stop_location"),
                },
                {
                    icon: '<i class="fa-solid fa-hand"></i>',
                    name: "Reason for stop",
                    description: settings.traffic_stop_reason ?? "",
                    actions: [{ setting: "traffic_stop_reason" }],
                },
                {
                    icon: `<i class="fa-solid fa-check"></i>`,
                    name: "Generate Report",
                    actions: [
                        {
                            required: [
                                "traffic_stop_colour",
                                "traffic_stop_ro",
                                "traffic_stop_occupants",
                                "traffic_stop_location",
                                "traffic_stop_plate",
                            ],
                        },
                        { generate: "traffic_stop" }
                    ],
                },
            ],
        },
    ];
}