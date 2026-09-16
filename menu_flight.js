function runwayPads(setting) {
  return [
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Helipad 1',
      actions: [
        { set: { setting: setting, value: 'Helipad 1' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Helipad 2',
      actions: [
        { set: { setting: setting, value: 'Helipad 2' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Gov Pad 1',
      actions: [
        { set: { setting: setting, value: 'Gov Pad 1' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'LSIA:30R',
      actions: [
        { set: { setting: setting, value: '30R' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'LSIA:30L',
      actions: [
        { set: { setting: setting, value: '30L' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'FZ:30E',
      actions: [
        { set: { setting: setting, value: '30E' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'FZ:30W',
      actions: [
        { set: { setting: setting, value: '30W' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'KSSA:25R',
      actions: [
        { set: { setting: setting, value: '25R' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'KSSA:7L',
      actions: [
        { set: { setting: setting, value: '7L' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'CAYO:20E',
      actions: [
        { set: { setting: setting, value: '20E' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'CAYO:20W',
      actions: [
        { set: { setting: setting, value: '20W' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Custom',
      actions: [
        { setting: setting },
        { navigate: 'back' }
      ]
    }
  ]
}

function airports(setting) {
  return [
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Los Santos International Airport',
      actions: [
        { set: { setting: setting, value: 'LSIA' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Sandy Shores Airfield',
      actions: [
        { set: { setting: setting, value: 'KSSA' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Grapeseed Airfield',
      actions: [
        { set: { setting: setting, value: 'GA' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Cayo Perico',
      actions: [
        { set: { setting: setting, value: 'CAYO' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Fort Zancudo',
      actions: [
        { set: { setting: setting, value: 'FZ' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Paleto',
      actions: [
        { set: { setting: setting, value: 'Paleto' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'City Hall',
      actions: [
        { set: { setting: setting, value: 'City Hall' } },
        { navigate: 'back' }
      ]
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Custom',
      actions: [
        { setting: setting },
        { navigate: 'back' }
      ]
    }
  ];
}

function menuFlight() {
  return [
    {
      icon: '<i class="fa-solid fa-tower-observation"></i>',
      name: "Alpha Communications",
      menu: [
        {
          icon: '<i class="fa-solid fa-plane-departure"></i>',
          name: "Asecnding from Sandy",
          actions: [
            { send: `/rlow ${settings.active_callsign} to dispatch, ascending to 600ft from Sandy Station, Helipad 1, 10-8 for calls` },
            { delay: 1500 },
            { send: `/atc ${settings.active_callsign} to TOWER, ascending to 600ft from Sandy Station, Helipad 1, Priority C` }
          ]
        },
        {
          icon: '<i class="fa-solid fa-plane-arrival"></i>',
          name: "Descending to Sandy",
          actions: [
            { send: `/rlow ${settings.active_callsign} to dispatch, descending to Sandy Station, Helipad 1` },
            { delay: 1500 },
            { send: `/atc ${settings.active_callsign} to TOWER, descending from 600ft to Sandy Station, Helipad 1` }
          ]
        },
        {
          icon: '<i class="fa-solid fa-plane-departure"></i>',
          name: "Asecnding from Paleto",
          actions: [
            { send: `/rlow ${settings.active_callsign} to dispatch, ascending to 600ft from Paleto Station, Helipad 1, 10-8 for calls` },
            { delay: 1500 },
            { send: `/atc ${settings.active_callsign} to TOWER, ascending to 600ft from Paleto Station, Helipad 1, Priority C` }
          ]
        },
        {
          icon: '<i class="fa-solid fa-plane-arrival"></i>',
          name: "Descending to Paleto",
          actions: [
            { send: `/rlow ${settings.active_callsign} to dispatch, descending to Paleto Station, Helipad 1` },
            { delay: 1500 },
            { send: `/atc ${settings.active_callsign} to TOWER, descending from 600ft to Paleto Station, Helipad 1` }
          ]
        },
        {
          icon: '<i class="fa-solid fa-plane-departure"></i>',
          name: "Asecnding from Davis",
          actions: [
            { send: `/rlow ${settings.active_callsign} to dispatch, ascending to 1500ft from Davis, Helipad 1, 10-8 for calls` },
            { delay: 1500 },
            { send: `/atc ${settings.active_callsign} to TOWER, ascending to 1500ft from Davis, Helipad 1, Priority C` }
          ]
        },
        {
          icon: '<i class="fa-solid fa-plane-arrival"></i>',
          name: "Descending to Davis",
          actions: [
            { send: `/rlow ${settings.active_callsign} to dispatch, descending to Davis, Helipad 1` },
            { delay: 1500 },
            { send: `/atc ${settings.active_callsign} to TOWER, descending from 1500ft to Davis, Helipad 1` }
          ]
        },
      ]
    },
    {
      icon: '<i class="fa-solid fa-plane-circle-check"></i>',
      name: "Flight Checks",
      menu: [
        {
          icon: '<i class="fa-solid fa-helicopter"></i>',
          name: "Helicopter - Internal",
          menu: [
            {
              icon: '1',
              name: "Check the cabin interior",
              actions: [
                { send: "/melow flicks on the battery switch, engages the circuit breaker and checks the fuel, instruments and lights are all operational" }
              ]
            },
            {
              icon: '2',
              name: "Pre engine start",
              actions: [
                { send: "/melow fastens {their} harness, putting on {their} headset" },
                { delay: 3500 },
                { send: "/melow checks all doors are secured, tests the controls and ensures the collective is fully down" }
              ]
            },
            {
              icon: '3',
              name: "Post engine start",
              actions: [
                { send: "/melow turns on the fuel pump and presses the ignition switch" },
                { delay: 3500 },
                { send: "/dolow Engine tempratures rising" }
              ]
            },
            {
              icon: '4',
              name: "~10 secs after engine start",
              actions: [
                { send: "/dolow Engine tempratures optimal" }
              ]
            },
            {
              icon: '5',
              name: "Shutdown procedure",
              actions: [
                { send: "/melow turns the engine off, disengages the fuel pump and switches off the electronics" }
              ]
            },
          ]
        },
        {
          icon: '<i class="fa-solid fa-helicopter"></i>',
          name: "Helicopter - External",
          menu: [
            {
              icon: '1',
              name: "Check the nose section",
              actions: [
                { send: "/melow checks the nose of the helicopter, examining the windshield, air vent and landing light" }
              ]
            },
            {
              icon: '2',
              name: "Check the landing gear",
              actions: [
                { send: "/melow checks the landing gear, looking for any signs of damage" }
              ]
            },
            {
              icon: '3',
              name: "Check the engine",
              actions: [
                { send: "/melow checks the engine, examining the air intake, fuel lines and overall condition" }
              ]
            },
            {
              icon: '4',
              name: "Check the main rotor",
              actions: [
                { send: "/melow checks the main rotor, examining the blades and pitch change boots" }
              ]
            },
            {
              icon: '5',
              name: "Check the tail rotor",
              actions: [
                { send: "/melow checks the tail rotor, examining the blades, gearbox oil and rod ends" }
              ]
            },
            {
              icon: '6',
              name: "Check the overall condition",
              actions: [
                { send: "/melow checks the overall condition of the aircraft, looking for any visible signs of damage" }
              ]
            },
          ]
        },
        {
          icon: '<i class="fa-solid fa-jet-fighter"></i>',
          name: "Plane - Internal",
          menu: [
            {
              icon: '1',
              name: "Check the cabin interior",
              actions: [
                { send: "/melow flicks on the battery switch, engages the circuit breaker and checks the fuel, instruments and lights are all operational" }
              ]
            },
            {
              icon: '2',
              name: "Pre engine start",
              actions: [
                { send: "/melow fastens {their} harness, putting on {their} headset" },
                { delay: 3500 },
                { send: "/melow checks all doors are secured, tests the controls and ensures the collective is fully down" }
              ]
            },
            {
              icon: '3',
              name: "Post engine start",
              actions: [
                { send: "/melow turns on the fuel pump and presses the ignition switch" },
                { delay: 3500 },
                { send: "/dolow Engine tempratures rising" }
              ]
            },
            {
              icon: '4',
              name: "~10 secs after engine start",
              actions: [
                { send: "/dolow Engine tempratures optimal" }
              ]
            },
            {
              icon: '5',
              name: "Shutdown procedure",
              actions: [
                { send: "/melow turns the engine off, disengages the fuel pump and switches off the electronics" }
              ]
            },
          ]
        },
        {
          icon: '<i class="fa-solid fa-jet-fighter"></i>',
          name: "Plane - External",
          menu: [
            {
              icon: '1',
              name: "Check the nose section",
              actions: [
                { send: "/melow checks the nose of the aircraft, examining the windshield, air vent and landing light" }
              ]
            },
            {
              icon: '2',
              name: "Check the landing gear",
              actions: [
                { send: "/melow checks the landing gear, looking for any signs of damage" }
              ]
            },
            {
              icon: '3',
              name: "Check the engine",
              actions: [
                { send: "/melow checks the engine, examining the air intake, fuel lines and overall condition" }
              ]
            },
            {
              icon: '4',
              name: "Check the flaps",
              actions: [
                { send: "/melow inspects the flaps and the airleons, ensuring full movement" }
              ]
            },
            {
              icon: '5',
              name: "Check the overall condition",
              actions: [
                { send: "/melow checks the overall condition of the aircraft, looking for any visible signs of damage" }
              ]
            }
          ]
        },
      ]
    },
    {
      icon: '<i class="fa-solid fa-tower-observation"></i>',
      name: "Civilian TOWER",
      menu: [
        {
          icon: '<i class="fa-solid fa-gear"></i>',
          name: 'Flight Plan',
          menu: [
            {
              icon: '<i class="fa-solid fa-plane-departure"></i>',
              name: 'Departing From Location',
              description: settings.atc_departure_location ?? '',
              menu: airports("atc_departure_location"),
            },
            {
              icon: '<i class="fa-solid fa-plane-departure"></i>',
              name: 'Departing From Runway/Pad',
              description: settings.atc_departure_entity ?? '',
              menu: runwayPads("atc_departure_entity"),
            },
            {
              icon: '<i class="fa-solid fa-gauge"></i>',
              name: 'Altitude',
              description: settings.atc_altitude ?? '',
              menu: [
                {
                  icon: '<i class="fa-solid fa-gauge"></i>',
                  name: '750ft',
                  actions: [
                    {
                      set: {
                        setting: "atc_altitude",
                        value: 750,
                      },
                    },
                    { navigate: "back" }
                  ]
                },
                {
                  icon: '<i class="fa-solid fa-gauge"></i>',
                  name: '2000ft',
                  actions: [
                    {
                      set: {
                        setting: "atc_altitude",
                        value: 2000,
                      },
                    },
                    { navigate: "back" }
                  ]
                },
                {
                  icon: '<i class="fa-solid fa-gauge"></i>',
                  name: '35000ft',
                  actions: [
                    {
                      set: {
                        setting: "atc_altitude",
                        value: 35000,
                      },
                    },
                    { navigate: "back" }
                  ]
                }
              ],
            },
            {
              icon: '<i class="fa-solid fa-compass"></i>',
              name: 'Heading',
              description: settings.atc_heading ?? '',
              menu: [
                {
                  icon: '<i class="fa-solid fa-compass"></i>',
                  name: 'Northbound',
                  actions: [
                    {
                      set: {
                        setting: "atc_heading",
                        value: 'northbound',
                      },
                    },
                    { navigate: "back" }
                  ]
                },
                {
                  icon: '<i class="fa-solid fa-compass"></i>',
                  name: 'Southbound',
                  actions: [
                    {
                      set: {
                        setting: "atc_heading",
                        value: 'southbound',
                      },
                    },
                    { navigate: "back" }
                  ]
                },
                {
                  icon: '<i class="fa-solid fa-compass"></i>',
                  name: 'Eastbound',
                  actions: [
                    {
                      set: {
                        setting: "atc_heading",
                        value: 'eastbound',
                      },
                    },
                    { navigate: "back" }
                  ]
                },
                {
                  icon: '<i class="fa-solid fa-compass"></i>',
                  name: 'Westbound',
                  actions: [
                    {
                      set: {
                        setting: "atc_heading",
                        value: 'westbound',
                      },
                    },
                    { navigate: "back" }
                  ]
                },
              ],
            },
            {
              icon: '<i class="fa-solid fa-plane-arrival"></i>',
              name: 'Arriving to Location',
              description: settings.atc_arrival_location ?? '',
              menu: airports("atc_arrival_location"),
            },
            {
              icon: '<i class="fa-solid fa-plane-arrival"></i>',
              name: 'Arriving on Runway/Pad',
              description: settings.atc_arrival_entity ?? '',
              menu: runwayPads("atc_arrival_entity"),
            }
          ]
        },
        {
          icon: '<i class="fa-solid fa-plane-departure"></i>',
          name: 'Basic take off and ascend',
          actions: [
            { required: ['active_callsign', 'atc_departure_location', 'atc_departure_entity', 'atc_altitude', 'atc_heading'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, taking off from ${settings.atc_departure_location} ${settings.atc_departure_entity}, ascending to ${settings.atc_altitude}ft and heading ${settings.atc_heading}`,
            },
          ]
        },
        {
          icon: '<i class="fa-solid fa-plane-arrival"></i>',
          name: 'Basic descend and land',
          actions: [
            { required: ['active_callsign', 'atc_altitude', 'atc_arrival_location', 'atc_arrival_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, descending from ${settings.atc_altitude}ft and landing at ${settings.atc_arrival_location} ${settings.atc_arrival_entity}`,
            },
          ]
        },
        {
          icon: '1',
          name: 'Taxi to departure',
          actions: [
            { required: ['active_callsign', 'atc_departure_location', 'atc_departure_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, taxiing to ${settings.atc_departure_location} ${settings.atc_departure_entity}`,
            },
          ]
        },
        {
          icon: '2',
          name: 'Ready for takeoff',
          actions: [
            { required: ['active_callsign', 'atc_departure_location', 'atc_departure_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, ready for takeoff ${settings.atc_departure_location} ${settings.atc_departure_entity}`,
            },
          ]
        },
        {
          icon: '3',
          name: 'Clear for takeoff',
          actions: [
            { required: ['active_callsign', 'atc_departure_location', 'atc_departure_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, clear for takeoff ${settings.atc_departure_location} ${settings.atc_departure_entity}?`,
            },
          ]
        },
        {
          icon: '4',
          name: 'Ascending to altitude',
          actions: [
            { required: ['active_callsign', 'atc_altitude', 'atc_departure_location', 'atc_departure_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, ascending to ${settings.atc_altitude}ft from ${settings.atc_departure_location} ${settings.atc_departure_entity}`,
            },
          ]
        },
        {
          icon: '5',
          name: 'Descending from altitude',
          actions: [
            { required: ['active_callsign', 'atc_altitude', 'atc_arrival_location', 'atc_arrival_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, descending from ${settings.atc_altitude}ft to ${settings.atc_arrival_location} ${settings.atc_arrival_entity}`,
            },
          ]
        },
        {
          icon: '6',
          name: 'Clearance to land',
          actions: [
            { required: ['active_callsign', 'atc_arrival_location', 'atc_arrival_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, clearance to land ${settings.atc_arrival_location} ${settings.atc_arrival_entity}?`,
            },
          ]
        },
        {
          icon: '7',
          name: 'On final approach',
          actions: [
            { required: ['active_callsign', 'atc_arrival_location', 'atc_arrival_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, on final approach to ${settings.atc_arrival_location} ${settings.atc_arrival_entity}`,
            },
          ]
        },
        {
          icon: '8',
          name: 'Touchdown / landed',
          actions: [
            { required: ['active_callsign', 'atc_arrival_location', 'atc_arrival_entity'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, touchdown ${settings.atc_arrival_location} ${settings.atc_arrival_entity}`,
            },
          ]
        },
        {
          icon: '9',
          name: 'Taxiing to hangar',
          actions: [
            { required: ['active_callsign', 'atc_arrival_location'] },
            {
              send: `/atc ${settings.active_callsign} to TOWER, taxiing to hangar from ${settings.atc_arrival_location}`,
            },
          ]
        }
      ]
    },
  ];
}