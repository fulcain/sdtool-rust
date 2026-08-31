var menu = [];

function colours(setting) {
  return [
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Black",
      actions: [
        {
          set: {
            setting: setting,
            value: "Black",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "White",
      actions: [
        {
          set: {
            setting: setting,
            value: "White",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Grey",
      actions: [
        {
          set: {
            setting: setting,
            value: "Grey",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Red",
      actions: [
        {
          set: {
            setting: setting,
            value: "Red",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Blue",
      actions: [
        {
          set: {
            setting: setting,
            value: "Blue",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Green",
      actions: [
        {
          set: {
            setting: setting,
            value: "Green",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Orange",
      actions: [
        {
          set: {
            setting: setting,
            value: "Orange",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Yellow",
      actions: [
        {
          set: {
            setting: setting,
            value: "Yellow",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Purple",
      actions: [
        {
          set: {
            setting: setting,
            value: "Purple",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Pink",
      actions: [
        {
          set: {
            setting: setting,
            value: "Pink",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-spray-can"></i>',
      name: "Chrome",
      actions: [
        {
          set: {
            setting: setting,
            value: "Chrome",
          },
        },
        { navigate: "back" },
      ],
    }
  ];
}

function locations(setting) {
  return [
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Senora Freeway",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Senora Freeway",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Great Ocean Highway",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Great Ocean Highway",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Los Santos Freeway",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Los Santos Freeway",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Route 68",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Route 68",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Union Road",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Union Road",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "East Joshua Road",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "East Joshua Road",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Joshua Road",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Joshua Road",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Senora Way",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Senora Way",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Senora Road",
      actions: [
        {
          set: {
            setting: "traffic_stop_location",
            value: "Senora Road",
          },
        },
        { navigate: "back" },
      ],
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: "Custom",
      actions: [
        { setting: "traffic_stop_location" },
        { navigate: "back" },
      ],
    },
  ]
}

function onDutyRp() {
  let actions = [];

  for (let i = 1; i <= 10; i++) {
    if (settings[`on_duty_${i}`] && settings[`on_duty_${i}`].length > 1) {
      actions.push({ send: settings[`on_duty_${i}`] });
      actions.push({ delay: 3500 });
    }
  }

  if (actions.length <= 0) return [{ required: ['on_duty_1'] }];

  actions.push({ send: `/time` });
  actions.push({ delay: 1500 });
  actions.push({ sendkey: `F1` });

  return actions;
}

const mainMenuKeys = {
  Duty: 'duty', Callsigns: 'callsigns', DD: 'dd', Procedure: 'procedure',
  'Scene Management': 'scene_management', 'BLS Kit': 'bls', 'Department Radio': 'department_radio',
  Utilities: 'utilities', Flight: 'flight', Hotkeys: 'hotkeys', About: 'about', Mechanic: 'mechanic'
};

function isMenuEnabled(key) {
  return settings.menu_visibility?.[key] !== false;
}

function menuVisibilityEntry(key, label) {
  const enabled = isMenuEnabled(key);
  return {
    icon: enabled ? '<i class="fa-solid fa-toggle-on text-success"></i>' : '<i class="fa-solid fa-toggle-off text-muted"></i>',
    name: `${enabled ? '✓' : '✗'} ${label}`,
    description: enabled ? 'ON — select to turn off' : 'OFF — select to turn on',
    actions: [{ toggleMenu: key }],
  };
}

function generateMenu() {
  menu = [
    {
      icon: '<i class="fa-regular fa-id-badge"></i>',
      name: "Duty",
      menu: [
        {
          icon: `<i class="fa-solid fa-play"></i>`,
          name: "On Duty RP",
          actions: onDutyRp(),
        },
        {
          icon: '<i class="fa-solid fa-car"></i>',
          name: "Start Watch Under Callsign",
          menu: [
            {
              icon: '1',
              name: settings.callsign_1 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_1'] },
                { set: { setting: "active_callsign", value: settings.callsign_1 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_1}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_1}` },
              ],
            },
            {
              icon: '2',
              name: settings.callsign_2 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_2'] },
                { set: { setting: "active_callsign", value: settings.callsign_2 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_2}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_2}` },
              ],
            },
            {
              icon: '3',
              name: settings.callsign_3 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_3'] },
                { set: { setting: "active_callsign", value: settings.callsign_3 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_3}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_3}` },
              ],
            },
            {
              icon: '4',
              name: settings.callsign_4 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_4'] },
                { set: { setting: "active_callsign", value: settings.callsign_4 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_4}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_4}` },
              ],
            },
            {
              icon: '5',
              name: settings.callsign_5 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_5'] },
                { set: { setting: "active_callsign", value: settings.callsign_5 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_5}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_5}` },
              ],
            },
            {
              icon: '6',
              name: settings.callsign_6 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_6'] },
                { set: { setting: "active_callsign", value: settings.callsign_6 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_6}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_6}` },
              ],
            },
            {
              icon: '7',
              name: settings.callsign_7 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_7'] },
                { set: { setting: "active_callsign", value: settings.callsign_7 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_7}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_7}` },
              ],
            },
            {
              icon: '8',
              name: settings.callsign_8 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_8'] },
                { set: { setting: "active_callsign", value: settings.callsign_8 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_8}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_8}` },
              ],
            },
            {
              icon: '9',
              name: settings.callsign_9 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_9'] },
                { set: { setting: "active_callsign", value: settings.callsign_9 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_9}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_9}` },
              ],
            },
            {
              icon: '10',
              name: settings.callsign_10 ?? '<i class="text-muted">not set</i>',
              actions: [
                { required: ['badge', 'callsign_10'] },
                { set: { setting: "active_callsign", value: settings.callsign_10 } },
                { send: `/rlow ${settings.badge} to dispatch, start of watch under ${settings.callsign_10}` },
                { delay: 1500 },
                { send: `/createunit ${settings.callsign_10}` },
              ],
            },
          ]
        },
        {
          icon: '<i class="fa-solid fa-car"></i>',
          name: "Change to Callsign",
          menu: [
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_1 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_1"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_1}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_1}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_1,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_2 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_2"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_2}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_2}` },
                { set: { setting: "active_callsign", value: settings.callsign_2 } }
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_3 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_3"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_3}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_3}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_3,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_4 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_4"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_4}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_4}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_4,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_5 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_5"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_5}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_5}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_5,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_6 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_6"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_6}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_6}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_6,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_7 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_7"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_7}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_7}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_7,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_8 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_8"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_8}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_8}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_8,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_9 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_9"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_9}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_9}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_9,
                  },
                },
              ],
            },
            {
              icon: `<i class="fa-solid fa-clock"></i>`,
              name: `${settings.callsign_10 ?? '<i class="text-muted">not set</i>'}`,
              actions: [
                { required: ["active_callsign", "callsign_10"] },
                { send: `/rlow ${settings.badge} to dispatch, show me resuming watch under ${settings.callsign_10}` },
                { delay: 1500 },
                { send: `/renameunit ${settings.callsign_10}` },
                {
                  set: {
                    setting: "active_callsign",
                    value: settings.callsign_10,
                  },
                },
              ],
            },
          ],
        },
        {
          icon: `<i class="fa-solid fa-plus"></i>`,
          name: "Unit to join",
          description: settings.joining_callsign ?? "",
          actions: [
            {
              required: ["active_callsign"],
            },
            { setting: "joining_callsign" },
          ],
        },
        {
          icon: `<i class="fa-solid fa-add"></i>`,
          name: `Join unit (${settings.joining_callsign ?? '<i class="text-muted">not set</i>'})`,
          actions: [
            {
              required: ["active_callsign", "joining_callsign"],
            },
            {
              send: `/rlow ${settings.badge} to dispatch, show me leaving unit ${settings.active_callsign} and joining unit ${settings.joining_callsign}`,
            },
            { delay: 1500 },
            { send: `/disbandunit` },
            { delay: 1500 },
            { send: `/leaveunit` },
            { delay: 1500 },
            { send: `/joinunit ${settings.joining_callsign}` },
            {
              set: {
                setting: "active_callsign",
                value: settings.joining_callsign,
              },
            },
          ],
        },
        {
          icon: `<i class="fa-solid fa-stop"></i>`,
          name: "Off Duty Civilian Clothes",
          actions: [
            {
              send: "/melow turns off their body cam and takes it off, placing it back on the charging dock",
            },
            { delay: 4500 },
            {
              send: "/melow takes off their uniform and changes back into their civilian clothing",
            },
          ],
        },
        {
          icon: `<i class="fa-solid fa-stop"></i>`,
          name: "End Watch",
          actions: [
            { required: ["badge", "active_callsign"] },
            { send: `/rlow ${settings.badge} to dispatch, end of watch` },
            { delay: 1500 },
            { send: "/disbandunit" },
            { delay: 1500 },
            { send: "/leaveunit" },
            {
              set: {
                setting: "active_callsign",
                value: null,
              },
            },
          ],
        },
      ]
    },
    {
      icon: '<i class="fa-solid fa-car"></i>',
      name: "Callsigns",
      menu: [
        {
          icon: '<i class="fa-solid fa-user-check"></i>',
          name: "Active Callsign",
          description: settings.active_callsign ?? '<i class="text-muted">not set</i>',
          actions: [{ setting: "active_callsign" }],
        },
        {
          icon: '1',
          name: settings.callsign_1 ?? '',
          actions: [{ setting: "callsign_1" }],
        },
        {
          icon: '2',
          name: settings.callsign_2 ?? '',
          actions: [{ setting: "callsign_2" }],
        },
        {
          icon: '3',
          name: settings.callsign_3 ?? '',
          actions: [{ setting: "callsign_3" }],
        },
        {
          icon: '4',
          name: settings.callsign_4 ?? '',
          actions: [{ setting: "callsign_4" }],
        },
        {
          icon: '5',
          name: settings.callsign_5 ?? '',
          actions: [{ setting: "callsign_5" }],
        },
        {
          icon: '6',
          name: settings.callsign_6 ?? '',
          actions: [{ setting: "callsign_6" }],
        },
        {
          icon: '7',
          name: settings.callsign_7 ?? '',
          actions: [{ setting: "callsign_7" }],
        },
        {
          icon: '8',
          name: settings.callsign_8 ?? '',
          actions: [{ setting: "callsign_8" }],
        },
        {
          icon: '9',
          name: settings.callsign_9 ?? '',
          actions: [{ setting: "callsign_9" }],
        },
        {
          icon: '10',
          name: settings.callsign_10 ?? '',
          actions: [{ setting: "callsign_10" }],
        },
      ],
    },
    {
      icon: '<i class="fa-solid fa-user-secret"></i>',
      name: "DD",
      menu: settings.sib != undefined && (settings.sib == 'sibrules' || settings.sib == 'rimmer') ? menuSib() : [],
    },
    {
      icon: '<i class="fa-solid fa-handcuffs"></i>',
      name: "Procedure",
      menu: [
        {
          icon: '<i class="fa-solid fa-traffic-light"></i>',
          name: "10-55 Traffic Stop",
          menu: [],
        },
        {
          icon: '<i class="fa-solid fa-ban"></i>',
          name: "10-66 Felony Stop",
          menu: menuFelonyStop(),
        },
        {
          icon: '<i class="fa-solid fa-wine-glass"></i>',
          name: "Breathalyzer",
          menu: [
            {
              icon: "1",
              name: "Take breathalyzer from cruiser",
              actions: [
                {
                  send: `/me takes a breathalyzer kit from the cruiser and pops the white cap off`,
                },
              ],
            },
            {
              icon: "2",
              name: "Hold breathalyzer in drivers mouth",
              actions: [
                {
                  send: `/me holds the breathalyzer to your mouth`,
                },
              ],
            },
            {
              icon: "3",
              name: "Look at the reading",
              actions: [
                {
                  send: `/me examines the breathalyzer reading`,
                },
              ],
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-handcuffs"></i>',
          name: "Arrest",
          menu: [
            {
              icon: "1",
              name: "Attempt to cuff",
              actions: [
                {
                  send: `/melow grabs a pair of cuffs from their belt and attempts to put them around your wrists`,
                },
              ],
            },
            {
              icon: "2",
              name: "Attempt to hold cuffs",
              actions: [
                {
                  send: `/melow attempts to take hold of you by the cuffs`,
                },
              ],
            },
            {
              icon: "3",
              name: "Attempt to frisk",
              actions: [
                {
                  send: `/melow attempts to search you thoroughly from head to toe`,
                },
              ],
            },
            {
              icon: "4",
              name: "ID located?",
              actions: [
                {
                  send: `/dolow Did I find any ID during my search?`,
                },
              ],
            },
            {
              icon: "5",
              name: "Looks at the ID and puts it back",
              actions: [
                {
                  send: `/melow takes a look at your ID and then puts it back`,
                },
              ],
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-link"></i>',
          name: "Impound",
          menu: [
            {
              icon: `1`,
              name: 'Lower the bed, from the cabin',
              description: '',
              actions: [
                { send: `/melow pulls a lever and lowers the bed to the ground` },
              ]
            },
            {
              icon: `2`,
              name: 'Fix the chains to the vehicle',
              actions: [
                { send: `/melow connects the winch to the undercarriage of the vehicle` },
              ]
            },
            {
              icon: `3`,
              name: 'Pull in the vehicle (Ctrl+X)',
              actions: [
                { send: `/melow presses a button and retracts the winch` },
              ]
            },
            {
              icon: `4`,
              name: 'Raise the bed, from the cabin',
              actions: [
                { send: `/melow pushes a lever and raises the bed from the ground` },
              ]
            },
            {
              icon: `5`,
              name: 'Tie down the vehicle, on the bed',
              actions: [
                { send: `/melow takes some clamps and ties down the vehicle to the bed` },
              ]
            },
            {
              icon: `6`,
              name: 'Release clamps from the vehicle',
              actions: [
                { send: `/melow releases the clamps from the vehicle` },
              ]
            },
            {
              icon: `7`,
              name: 'Set tow position, then move forwards',
              actions: [
                { send: `/towposition` },
              ]
            },
            {
              icon: `8`,
              name: 'Lower the bed, at impound, from cabin',
              actions: [
                { send: `/melow pulls a lever and lowers the bed to the ground` },
              ]
            },
            {
              icon: `9`,
              name: 'Release the vehicle from the winch',
              actions: [
                { send: `/melow presses a button and releases the winch` },
              ]
            },
            {
              icon: `10`,
              name: 'Un tow the vehicle, from cabin',
              actions: [
                { send: `/untow` },
              ]
            },
            {
              icon: `11`,
              name: 'Un hook the vehicle from the winch',
              actions: [
                { send: `/melow unhooks the winch from the undercarriage of the vehicle` },
              ]
            },
            {
              icon: `12`,
              name: 'Plate of the vehicle',
              description: settings.impound_vehicle_plate ?? '<i class="text-muted">not set</i>',
              actions: [
                { setting: 'impound_vehicle_plate' }
              ]
            },
            {
              icon: `13`,
              name: 'Take a picture of the vehicle',
              actions: [
                { send: `/record` },
                { delay: 1500 },
                { send: `/melow takes a picture of the vehicle` },
                { delay: 1500 },
                { send: `/record` },
                { delay: 1500 },
                { send: `/time` },
                { delay: 1500 },
                { sendkey: `F1` },
              ]
            },
            {
              icon: `14`,
              name: 'Impound the vehicle',
              actions: [
                { required: ['impound_vehicle_plate'] },
                { send: `/impound ${settings.impound_vehicle_plate}` },
              ]
            },
            {
              icon: `<i class="fa-solid fa-keyboard"></i>`,
              name: "Report",
              menu: [
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "MDC Import",
                  actions: [{ mdc: ["impound_vehicle_owner", "impound_vehicle_model", "impound_vehicle_plate", "impound_vehicle_vin", "impound_vehicle_owner_number"] }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Vehicle Colour",
                  description: settings.impound_vehicle_colour ?? "",
                  menu: colours("impound_vehicle_colour"),
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Vehicle Model",
                  description: settings.impound_vehicle_model ?? "",
                  actions: [{ setting: "impound_vehicle_model" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Vehicle Plate",
                  description: settings.impound_vehicle_plate ?? "",
                  actions: [{ setting: "impound_vehicle_plate" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Vehicle VIN",
                  description: settings.impound_vehicle_vin ?? "",
                  actions: [{ setting: "impound_vehicle_vin" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Vehicle Owner",
                  description: settings.impound_vehicle_owner ?? "",
                  actions: [{ setting: "impound_vehicle_owner" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Vehicle Owner",
                  description: settings.impound_vehicle_owner_number ?? "",
                  actions: [{ setting: "impound_vehicle_owner_number" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Location",
                  description: settings.impound_location ?? "",
                  menu: [
                    {
                      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
                      name: "Paleto",
                      actions: [
                        {
                          set: {
                            setting: "impound_location",
                            value: "Paleto",
                          },
                        },
                        { navigate: "back" },
                      ],
                    },
                    {
                      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
                      name: "Downtown",
                      actions: [
                        {
                          set: {
                            setting: "impound_location",
                            value: "Downtown",
                          },
                        },
                        { navigate: "back" },
                      ],
                    }
                  ]
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Deputies Involved",
                  description: settings.impound_deputies ?? "",
                  actions: [{ setting: "impound_deputies" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Image URL of the vehicle",
                  description: settings.impound_image_url ?? "",
                  actions: [{ setting: "impound_image_url" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Description of vehicle condition",
                  description: settings.impound_vehicle_condition ?? "",
                  actions: [{ setting: "impound_vehicle_condition" }],
                },
                {
                  icon: `<i class="fa-solid fa-keyboard"></i>`,
                  name: "Reason for impound",
                  description: settings.impound_reason ?? "",
                  actions: [{ setting: "impound_reason" }],
                },
                {
                  icon: `<i class="fa-solid fa-check"></i>`,
                  name: "Generate Report",
                  actions: [
                    { required: ['name', 'badge', 'active_callsign', 'impound_plate', 'impound_vehicle_colour', 'impound_location', 'impound_deputies', 'impound_image_url', 'impound_vehicle_condition', 'impound_reason'] },
                    { generate: "impound" }
                  ],
                },
              ]
            }
          ],
        },
      ],
    },
    {
      icon: '<i class="fa-solid fa-road-barrier"></i>',
      name: "Scene Management",
      menu: [
        {
          icon: "1",
          name: "Grab barriers from cruiser trunk",
          actions: [
            {
              send: `/melow grabs some barriers from the trunk of the cruiser, placing them under their arms`,
            },
          ],
        },
        {
          icon: "2",
          name: "Construct barriers",
          actions: [
            {
              send: "/melow unfolds the barriers one by one and secures them in place",
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Arrow",
          actions: [{ send: "/blockade arrow" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Blue Barrier",
          actions: [{ send: "/blockade barrier" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Red Road Barrier",
          actions: [{ send: "/blockade barrier2" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Police Tape",
          actions: [{ send: "/blockade barrier3" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Body Collection Tape",
          actions: [{ send: "/blockade barrier4" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Medical Tape",
          actions: [{ send: "/blockade barrier5" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Cone",
          actions: [{ send: "/blockade cone" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Evidence Marker 1",
          actions: [{ send: "/blockade em1" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Evidence Marker 2",
          actions: [{ send: "/blockade em2" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Evidence Marker 3",
          actions: [{ send: "/blockade em3" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Evidence Marker 4",
          actions: [{ send: "/blockade em4" }]
        },
        {
          icon: '<i class="fa-solid fa-road-barrier"></i>',
          name: "Blockade - Evidence Marker 5",
          actions: [{ send: "/blockade em5" }]
        },
        {
          icon: '<i class="fa-solid fa-times"></i>',
          name: "/RemoveBlockade",
          actions: [{ send: "/RemoveBlockade" }]
        },
        {
          icon: `<i class="fa-solid fa-times"></i>`,
          name: "Destruct barriers",
          actions: [
            {
              send: "/melow folds the barriers one by one, picking them up as they go along",
            },
            { delay: 1500 },
            { send: "/RemoveAllBlockades" },
          ],
        },
        {
          icon: "4",
          name: "Put barriers back in cruiser trunk",
          actions: [
            {
              send: "/melow places the barriers back in the trunk of the cruiser",
            },
          ],
        },
      ],
    },
    menuBLS(),
    {
      icon: '<i class="fa-solid fa-walkie-talkie"></i>',
      name: "Department Radio",
      menu: [
        {
          icon: '<i class="fa-solid fa-user-group"></i>',
          name: "Number of 10-15s",
          description: settings.department_num_1015 ?? "",
          menu: [
            {
              icon: '<i class="fa-solid fa-user"></i>',
              name: "1",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 1,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-user-group"></i>',
              name: "2",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 2,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-users"></i>',
              name: "3",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 3,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-people-group"></i>',
              name: "4",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 4,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-people-group"></i>',
              name: "5",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 5,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-people-group"></i>',
              name: "6",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 6,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-people-group"></i>',
              name: "7",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 7,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-people-group"></i>',
              name: "8",
              actions: [
                {
                  set: {
                    setting: "department_num_1015",
                    value: 8,
                  },
                },
                { navigate: "back" },
              ],
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-clock"></i>',
          name: "ETA (minutes)",
          description: settings.department_eta_1015 ?? "",
          menu: [
            {
              icon: '<i class="fa-solid fa-clock"></i>',
              name: "1 minutes",
              actions: [
                {
                  set: {
                    setting: "department_eta_1015",
                    value: 1,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-clock"></i>',
              name: "2 minutes",
              actions: [
                {
                  set: {
                    setting: "department_eta_1015",
                    value: 2,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-clock"></i>',
              name: "3 minutes",
              actions: [
                {
                  set: {
                    setting: "department_eta_1015",
                    value: 3,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-clock"></i>',
              name: "4 minutes",
              actions: [
                {
                  set: {
                    setting: "department_eta_1015",
                    value: 4,
                  },
                },
                { navigate: "back" },
              ],
            },
            {
              icon: '<i class="fa-solid fa-clock"></i>',
              name: "5 minutes",
              actions: [
                {
                  set: {
                    setting: "department_eta_1015",
                    value: 5,
                  },
                },
                { navigate: "back" },
              ],
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-user-lock"></i>',
          name: `Notify of 10-15's enroute`,
          description: `SD to DOC, enroute with ${settings.department_num_1015}x 10-15${settings.department_num_1015 != 1 ? 's' : ''}, eta ${settings.department_eta_1015} minute${settings.department_eta_1015 != 1 ? 's' : ''}, able to receive?`,
          actions: [
            { required: ["department_num_1015", "department_eta_1015"] },
            {
              send: `/deplow SD to DOC, enroute with ${settings.department_num_1015}x 10-15${settings.department_num_1015 != 1 ? 's' : ''}, eta ${settings.department_eta_1015} minute${settings.department_eta_1015 != 1 ? 's' : ''}, able to receive?`,
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-car"></i>',
          name: `Pursuit Entering PD Juro`,
          description: `SD to PD, pursuit entering your jurisdiction, code 4`,
          actions: [
            { required: ["department_num_1015", "department_eta_1015"] },
            {
              send: `/deplow SD to PD, pursuit entering your jurisdiction, code 4`,
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-helicopter"></i>',
          name: `Pursuit entering PD Juro`,
          description: `SD to PD, pursuit entering your jurisdiction, with Alpha above, code 4`,
          actions: [
            { required: ["department_num_1015", "department_eta_1015"] },
            {
              send: `/deplow SD to PD, pursuit entering your jurisdiction, with Alpha above, code 4`,
            },
          ],
        },
        {
          icon: '<i class="fa-solid fa-triangle-exclamation"></i>',
          name: `Pursuit entering PD Juro (Code 3, JTAC 1)`,
          description: `SD to PD, pursuit entering your jurisdiction, code 3, JTAC-1`,
          actions: [
            { required: ["department_num_1015", "department_eta_1015"] },
            {
              send: `/deplow SD to PD, pursuit entering your jurisdiction, code 3, JTAC-1`,
            },
          ],
        },
      ],
    },
    {
      icon: '<i class="fa-solid fa-terminal"></i>',
      name: "Utilities",
      menu: [
        {
          icon: '<i class="fa-solid fa-car"></i>',
          name: "Delete Cruiser",
          actions: [{ send: `/delcruiser` }],
        },
        {
          icon: '<i class="fa-solid fa-money-check-dollar"></i>',
          name: "Pay Toll",
          actions: [{ send: `/paytoll` }],
        },
        {
          icon: '<i class="fa-solid fa-dungeon"></i>',
          name: "Gate",
          actions: [{ send: `/gate` }],
        },
        {
          icon: '<i class="fa-solid fa-gauge-high"></i>',
          name: "Cruise Control",
          menu: [
            {
              icon: '<i class="fa-solid fa-gauge"></i>',
              name: "50 kmh",
              actions: [{ send: `/cruise 50` }],
            },
            {
              icon: '<i class="fa-solid fa-gauge"></i>',
              name: "80 kmh",
              actions: [{ send: `/cruise 80` }],
            },
            {
              icon: '<i class="fa-solid fa-gauge-high"></i>',
              name: "120 kmh",
              actions: [{ send: `/cruise 120` }],
            },
            {
              icon: '<i class="fa-solid fa-gauge-high"></i>',
              name: "145 kmh",
              actions: [{ send: `/cruise 145` }],
            },
          ],
        },
      ],
    },
    {
      icon: '<i class="fa-solid fa-helicopter"></i>',
      name: "Flight",
      menu: menuFlight()
    },
    {
      icon: '<i class="fa-solid fa-keyboard"></i>',
      name: "Hotkeys",
      menu: [
        {
          icon: '<i class="fa-solid fa-arrow-up"></i>',
          name: 'Navigate Up',
          description: keybinds.up ?? '<i class="text-muted">not set (required)</i>',
          actions: [{ keybind: "up", required: true }],
        },
        {
          icon: '<i class="fa-solid fa-arrow-up"></i>',
          name: 'Navigate Down',
          description: keybinds.down ?? '<i class="text-muted">not set (required)</i>',
          actions: [{ keybind: "down", required: true }],
        },
        {
          icon: '<i class="fa-solid fa-arrow-left"></i>',
          name: 'Go Back / Close Menu',
          description: keybinds.back ?? '<i class="text-muted">not set (required)</i>',
          actions: [{ keybind: "back", required: true }],
        },
        {
          icon: '<i class="fa-solid fa-arrow-right"></i>',
          name: 'Enter / Select',
          description: keybinds.enter ?? '<i class="text-muted">not set (required)</i>',
          actions: [{ keybind: "enter", required: true }],
        },
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("copy_lp") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: 'Copy LP from Chat',
          description: keybinds.copy_lp ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.copy_lp ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "copy_lp", command: "/copy_lp", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "copy_lp", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("cruise_80") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/cruise 80',
          description: keybinds.cruise_80 ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.cruise_80 ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "cruise_80", command: "/cruise 80", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "cruise_80", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("cruise_120") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/cruise 120',
          description: keybinds.cruise_120 ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.cruise_120 ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "cruise_120", command: "/cruise 120", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "cruise_120", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("cruise_145") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/cruise 145',
          description: keybinds.cruise_145 ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.cruise_145 ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "cruise_145", command: "/cruise 145", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "cruise_145", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("gate") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/gate',
          description: keybinds.gate ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.gate ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "gate", command: "/gate", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "gate", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("setcall") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/setcall -1',
          description: keybinds.setcall ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.setcall ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "setcall", command: "/setcall -1", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "setcall", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("delcruiser") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/delcruiser',
          description: keybinds.delcruiser ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.delcruiser ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "delcruiser", command: "/delcruiser", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "delcruiser", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("paytoll") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/paytoll',
          description: keybinds.paytoll ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.paytoll ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "paytoll", command: "/paytoll", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "paytoll", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("take_stinger") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/takestinger',
          description: keybinds.take_stinger ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.take_stinger ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "take_stinger", command: "/takestinger", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "take_stinger", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("remove_blockade") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/removeblockade',
          description: keybinds.remove_blockade ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.remove_blockade ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "remove_blockade", command: "/removeblockade", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "remove_blockade", isBuiltIn: true }],
            },
          ],
        }] : []),
        ...(!settings.deleted_keybinds || !settings.deleted_keybinds.includes("remove_all_blockades") ? [{
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: '/removeallblockades',
          description: keybinds.remove_all_blockades ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds.remove_all_blockades ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: "remove_all_blockades", command: "/removeallblockades", canDelete: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: "remove_all_blockades", isBuiltIn: true }],
            },
          ],
        }] : []),
        // Custom keybinds
        ...(settings.custom_keybinds || []).map(custom => ({
          icon: '<i class="fa-solid fa-keyboard"></i>',
          name: custom.name,
          description: keybinds[custom.id] ?? '<i class="text-muted">not set</i>',
          menu: [
            {
              icon: '<i class="fa-solid fa-keyboard"></i>',
              name: 'Assign Keybind',
              description: keybinds[custom.id] ?? '<i class="text-muted">not set</i>',
              actions: [{ keybind: custom.id, command: custom.command, canDelete: true, isCustom: true }],
            },
            {
              icon: '<i class="fa-solid fa-edit"></i>',
              name: 'Edit Name & Command',
              actions: [{ editKeybind: custom.id, isCustom: true }],
            },
            {
              icon: '<i class="fa-solid fa-trash"></i>',
              name: 'Delete Keybind',
              actions: [{ deleteKeybind: custom.id, isCustom: true }],
            },
          ],
        })),
        {
          icon: '<i class="fa-solid fa-plus"></i>',
          name: 'Add Custom Keybind',
          description: 'Create a new custom keybind',
          actions: [{ addKeybind: true }],
        },
      ]
    },
    {
      icon: '<i class="fa-solid fa-circle-info"></i>',
      name: "About",
      menu: [
        {
          icon: '<i class="fa-solid fa-circle-info"></i>',
          name: 'Made by Xylum',
          description: 'xylumlive@gmail.com'
        }
      ],
    },
    {
      icon: '<i class="fa-solid fa-cog"></i>',
      name: "Settings",
      menu: [
        {
          icon: '<i class="fa-solid fa-sliders"></i>',
          name: 'Main Menu Items',
          description: 'Enable or disable main menu sections',
          menu: [
            menuVisibilityEntry('duty', 'Duty'),
            menuVisibilityEntry('callsigns', 'Callsigns'),
            menuVisibilityEntry('dd', 'DD'),
            menuVisibilityEntry('procedure', 'Procedure'),
            menuVisibilityEntry('scene_management', 'Scene Management'),
            menuVisibilityEntry('bls', 'BLS Kit'),
            menuVisibilityEntry('department_radio', 'Department Radio'),
            menuVisibilityEntry('utilities', 'Utilities'),
            menuVisibilityEntry('flight', 'Flight'),
            menuVisibilityEntry('hotkeys', 'Hotkeys'),
            menuVisibilityEntry('about', 'About'),
            menuVisibilityEntry('mechanic', 'Mechanic'),
          ],
        },
        {
          icon: '',
          name: 'On Duty RP',
          menu: [
            {
              icon: '1',
              name: settings.on_duty_1 ?? '',
              actions: [{ setting: "on_duty_1" }],
            },
            {
              icon: '2',
              name: settings.on_duty_2 ?? '',
              actions: [{ setting: "on_duty_2" }],
            },
            {
              icon: '3',
              name: settings.on_duty_3 ?? '',
              actions: [{ setting: "on_duty_3" }],
            },
            {
              icon: '4',
              name: settings.on_duty_4 ?? '',
              actions: [{ setting: "on_duty_4" }],
            },
            {
              icon: '5',
              name: settings.on_duty_5 ?? '',
              actions: [{ setting: "on_duty_5" }],
            },
            {
              icon: '6',
              name: settings.on_duty_6 ?? '',
              actions: [{ setting: "on_duty_6" }],
            },
            {
              icon: '7',
              name: settings.on_duty_7 ?? '',
              actions: [{ setting: "on_duty_7" }],
            },
            {
              icon: '8',
              name: settings.on_duty_8 ?? '',
              actions: [{ setting: "on_duty_8" }],
            },
            {
              icon: '9',
              name: settings.on_duty_9 ?? '',
              actions: [{ setting: "on_duty_9" }],
            },
            {
              icon: '10',
              name: settings.on_duty_10 ?? '',
              actions: [{ setting: "on_duty_10" }],
            }
          ]
        },
        {
          icon: '<i class="fa-solid fa-user"></i>',
          name: "Name",
          description: settings.name ?? "",
          actions: [{ setting: "name" }],
        },
        {
          icon: '<i class="fa-solid fa-id-badge"></i>',
          name: "Badge Number",
          description: settings.badge ?? "",
          actions: [{ setting: "badge" }],
        },
        {
          icon: '<i class="fa-solid fa-stopwatch"></i>',
          name: "Command Delay (milliseconds)",
          description: `${settings.command_delay_ms ?? 1500} ms`,
          actions: [{ setting: "command_delay_ms" }],
        },
        {
          icon: '<i class="fa-solid fa-user-secret"></i>',
          name: "DD Password",
          description: settings.sib ? '••••••••' : "",
          actions: [{ setting: "sib" }],
        },
        {
          icon: '<i class="fa-solid fa-file-import"></i>',
          name: 'Import / Export Settings',
          description: 'Import or export settings, keybinds, and DD data',
          menu: [
            {
              icon: '<i class="fa-solid fa-file-import"></i>',
              name: 'Import Settings',
              description: 'Load settings, keybinds, and DD data from a file',
              actions: [{ settingsImport: 'import' }],
            },
            {
              icon: '<i class="fa-solid fa-file-export"></i>',
              name: 'Export Settings',
              description: 'Save settings, keybinds, and DD data to a file',
              actions: [{ settingsImport: 'export' }],
            },
          ],
        },
      ],
    },
    menuMechanic()
  ];

  menu = menu.filter((item) => item && (item.name === 'Settings' || !mainMenuKeys[item.name] || isMenuEnabled(mainMenuKeys[item.name])));

  const settingsItem = menu.find((item) => item.name === 'Settings');
  menu = menu.filter((item) => item.name !== 'Settings');
  menu.push(settingsItem);

}
