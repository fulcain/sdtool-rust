function ddRadioBuiltins() {
  return [
    {
      id: 'builtin_surveillance',
      icon: '<i class="fa-solid fa-user-secret"></i>',
      name: 'Conducting Surveillance on a Person of Interest',
      message: '/dep SD to PD, show a unit entering your jurisdiction for surveillance on a person of interest',
    },
    {
      id: 'builtin_gang',
      icon: '<i class="fa-solid fa-people-group"></i>',
      name: 'Gang-Related Investigation',
      message: '/dep SD to PD, show a unit entering your jurisdiction for gang-related investigations',
    },
  ];
}

function menuTrace(quick) {
  let menu = [];
  menu.push({
    icon: '<i class="fa-solid fa-plus"></i>',
    name: 'Import List',
    description: 'Copy & paste from the Case Log',
    actions: [
      { setting: 'trace_import' }
    ]
  });

  menu.push({
    icon: '<i class="fa-solid fa-clock"></i>',
    name: 'Trace cooldown (seconds)',
    description: 'Seconds between traces (default: 20)',
    actions: [
      { setting: 'trace_cooldown_seconds' }
    ]
  });

  // Loop through settings.trace_import and add to list
  // The format is name,number,name,number and name may have spoaces
  if (settings.trace_import) {
    // Split the string by tab and space
    const parts = settings.trace_import.split(/\t| /);
    console.log('parts', parts);

    // Initialize an empty array to hold the data objects
    const data = [];

    // Loop through the parts array and create objects
    for (let i = 0; i < parts.length; i += 3) {
      const name = `${parts[i]} ${parts[i + 1]}`;
      const number = parseInt(parts[i + 2], 10);
      data.push({ name: name, number: number });
    }

    console.log('data', data);

    menu.push({
      icon: ``,
      name: '/ame starts tracing',
      actions: [
        { send: `/ame opens the MDC, navigating to the tracing app and conducts a series of traces` },
      ]
    });

    // Loop through the data array and add to the list
    for (let i = 0; i < data.length; i++) {
      let actions = [];

      if (quick) {
        actions.push({ send: `/trace ${data[i].number}` });
      } else {
        actions.push({ send: `/trace ${data[i].number}` });
        actions.push({ delay: 3000 });
        actions.push({ send: settings.last_trace == data[i].number ? `/ame opens the MDC and refreshes the trace` : `/ame opens the MDC, enters the phone number into the tracing app and clicks trace` });
        actions.push({ set: { setting: "last_trace", value: data[i].number } });
      }

      menu.push({
        icon: `<i class="fa-solid fa-phone-volume"></i>`,
        name: data[i].name,
        actions: actions
      });
    }
  }

  return menu;
}

function menuSib() {
  return [
    {
      icon: `<i class="fa-solid fa-book-open"></i> `,
      name: 'Trace List - Quick',
      menu: menuTrace(true)
    },
    {
      icon: `<i class="fa-solid fa-book-open"></i> `,
      name: 'Trace List - Long',
      menu: menuTrace(false)
    },
    {
      icon: '<i class="fa-solid fa-location-crosshairs"></i>',
      name: 'Trace',
      menu: [
        {
          icon: `<i class= "fa-solid fa-phone-volume" ></i>`,
          name: 'Phone Number',
          description: settings.trace ?? '',
          actions: [
            { setting: 'trace' }
          ]
        },
        {
          icon: `<i class="fa-solid fa-location-dot" ></i>`,
          name: 'Trace Number',
          actions: [
            { required: ['trace'] },
            { send: `/trace ${settings.trace} ` },
            { delay: 3000 },
            { send: settings.last_trace == settings.trace ? `/ame opens the MDC and refreshes the trace` : `/ame opens the MDC, enters the phone number into the tracing app and clicks trace` },
            { set: { setting: "last_trace", value: settings.trace } }
          ]
        }
      ]
    },
    {
      icon: '<i class="fa-solid fa-lightbulb"></i>',
      name: "Siren",
      menu: [
        {
          icon: `<i class="fa-solid fa-toggle-on"></i>`,
          name: "Add siren to vehicle",
          actions: [
            {
              send: "/melow opens the glove compartment, retrieving a siren and fixing it to the vehicle",
            },
            { delay: 1500 },
            { send: "/siren" },
          ],
        },
        {
          icon: `<i class="fa-solid fa-toggle-off"></i>`,
          name: "Remove siren from vehicle",
          actions: [
            {
              send: "/melow removes the siren from the vehicle and places it back in the glove compartment",
            },
            { delay: 1500 },
            { send: "/siren" },
          ],
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Banshee GTS`,
          actions: [
            { send: `/siren -0.1 -0.51 -0.1` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `10F Widebody`,
          actions: [
            { send: `/siren 0.1 -0.3 0.3` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `D5`,
          actions: [
            { send: `/siren 0.0 -0.6 0.37` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Corsita`,
          actions: [
            { send: `/siren 0.1 -0.3 0.3` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Elegy`,
          actions: [
            { send: `/siren Retro Custom 0 -0.6 0.4` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Itali GTO`,
          actions: [
            { send: `/siren 0.1 -0.9 0.3` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Jugular`,
          actions: [
            { send: `/siren 0.1 -0.6 0.4` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `La Courouse`,
          actions: [
            { send: `/siren 0.1 -0.6 0.5` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Paragon R`,
          actions: [
            { send: `/siren 0.2 -0.6 0.4` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Sentinel Classic Widebody`,
          actions: [
            { send: `/siren 0.1 -0.5 0.4` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Sultan RS Classic`,
          actions: [
            { send: `/siren 0.1 -0.7 0.45` }
          ]
        },
        {
          icon: `<i class="fa-solid fa-car"></i>`,
          name: `Vigero`,
          actions: [
            { send: `/siren 0 -0.7 0.4` }
          ]
        },
      ]
    },
    {
      icon: '<i class="fa-solid fa-walkie-talkie"></i>',
      name: 'Department Radio',
      menu: [
        ...ddRadioBuiltins().map((b) => {
          const isDeleted = (settings.deleted_department_radio || []).includes(b.id);
          if (isDeleted) return null;
          const override = (settings.custom_department_radio || []).find(c => c.id === b.id);
          const call = override ? { ...b, ...override, isBuiltin: true } : { ...b, isBuiltin: true };
          const desc = call.description || String(call.message || '').replace(/^\/dep\s+/i, '');
          return {
            icon: call.icon,
            name: call.name,
            description: desc,
            menu: [
              {
                icon: '<i class="fa-solid fa-paper-plane"></i>',
                name: 'Send',
                description: call.message,
                actions: [{ send: call.message }]
              },
              {
                icon: '<i class="fa-solid fa-edit"></i>',
                name: 'Edit Call',
                actions: [{ editDepartmentRadio: call.id, isBuiltin: true }]
              },
              {
                icon: '<i class="fa-solid fa-trash"></i>',
                name: 'Delete Call',
                actions: [{ deleteDepartmentRadio: call.id, isBuiltin: true }]
              },
            ]
          };
        }).filter(Boolean),
        ...(settings.custom_department_radio || []).filter(c => !c.isBuiltin).map((call) => {
          const desc = call.description || String(call.message || '').replace(/^\/dep\s+/i, '');
          return {
            icon: '<i class="fa-solid fa-radio"></i>',
            name: call.name,
            description: desc,
            menu: [
              {
                icon: '<i class="fa-solid fa-paper-plane"></i>',
                name: 'Send',
                description: call.message,
                actions: [{ send: call.message }]
              },
              {
                icon: '<i class="fa-solid fa-edit"></i>',
                name: 'Edit Call',
                actions: [{ editDepartmentRadio: call.id }]
              },
              {
                icon: '<i class="fa-solid fa-trash"></i>',
                name: 'Delete Call',
                actions: [{ deleteDepartmentRadio: call.id }]
              },
            ]
          };
        }),
        {
          icon: '<i class="fa-solid fa-plus"></i>',
          name: 'Add Custom Department Radio Call',
          description: 'Create a custom department radio message',
          actions: [{ addDepartmentRadio: true }],
        },
      ]
    },
    {
      icon: '<i class="fa-solid fa-play"></i>',
      name: 'Civilian Clothes RP',
      actions: [
        { send: `/melow detaches {their} bodycam, changes into {their} civilian clothes, then reattaches {their} bodycam` },
        { delay: 3000 },
        { send: `/time` },
        { delay: 3000 },
        { sendkey: `F1` }
      ]
    },
    {
      icon: `<i class= "fa-solid fa-person-rifle" ></i>`,
      name: 'Gunshot Residue Test',
      menu: [
        {
          icon: '1',
          name: 'Equip fresh latex gloves',
          actions: [
            { send: `/melow takes a fresh pair of latex gloves from the GSR kit and puts them on` }
          ]
        },
        {
          icon: '2',
          name: 'Take a swab from the kit',
          actions: [
            { send: `/melow removes a magnifying container from the GSR kit, removing a cotton swab and vial from it` }
          ]
        },
        {
          icon: '3',
          name: 'Take a swab from the kit',
          actions: [
            { send: `/melow gently starts swabbing the swab across your hand and forearm, ensuring the webbing is swabbed well` }
          ]
        },
        {
          icon: '4',
          name: 'Put the swab back in the vial',
          actions: [
            { send: `/melow places the swab back into the container, snapping the vial to allow the liquid to mix, closing the lid afterwards` }
          ]
        },
        {
          icon: '5',
          name: 'Hold the vial up to the light',
          actions: [
            { send: `/melow holds the vial up to the light and examines it closely` }
          ]
        },
        {
          icon: '6',
          name: '/do Do I see any residue?',
          actions: [
            { send: `/dolow Do I see any brown/blue particles, indicating a positive test?` }
          ]
        }
      ],
    },
    {
      icon: `<i class= "fa-solid fa-gun" ></i>`,
      name: 'Ballistic Analysis',
      menu: [
        {
          icon: '<i class="fa-solid fa-gun"></i>',
          name: '/analysebullets',
          actions: [
            { send: `/analysebullets` }
          ]
        },
        {
          icon: '1',
          name: 'Equip fresh latex gloves',
          actions: [
            { send: `/melow takes a fresh pair of latex gloves from the ballistic kit and puts them on` }
          ]
        },
        {
          icon: '2',
          name: 'Take out magnifyer and analyse',
          actions: [
            { send: `/melow takes a magnifyer from the ballistics kit, placing both bullets underneath` }
          ]
        },
        {
          icon: '3',
          name: 'Examine the engravings',
          actions: [
            { send: `/melow pays close attention to the engravings on the bullets, comparing them closely` }
          ]
        },
      ],
    },
    {
      icon: `<i class= "fa-solid fa-fingerprint" ></i>`,
      name: 'Fingerprint Analysis',
      menu: [
        {
          icon: '1',
          name: 'Equip fresh latex gloves',
          actions: [
            { send: `/melow takes a fresh pair of latex gloves from the fingerprint kit and puts them on` }
          ]
        },
        {
          icon: '2',
          name: 'Take out fingerprint items',
          actions: [
            { send: `/melow takes a zephyr brush, aluminum powder, lifting tape and a lifting card from the fingerprint kit` }
          ]
        },
        {
          icon: '3',
          name: 'Coat the brush in powder',
          actions: [
            { send: `/melow coats the brush in aluminum powder, tapping the excess powder off the brush on the edge of the container` }
          ]
        },
        {
          icon: '4',
          name: 'Brush the item',
          actions: [
            { send: `/melow gently moves the brush across the item, attempting to identify a fingerprint` }
          ]
        },
        {
          icon: '5',
          name: 'Apply the lifting tape',
          actions: [
            { send: `/melow applies the lifting tape on what looks to be a print, smoothing it over with {their} finger` }
          ]
        },
        {
          icon: '6',
          name: 'Lift the print',
          actions: [
            { send: `/melow lifts the tape from the print, transferring it to the lift card, smoothing it over with {their} finger` }
          ]
        },
        {
          icon: '7',
          name: 'Scan lift card on MDC',
          actions: [
            { send: `/melow gently places the lift card onto the fingerprint scanner attached to the MDC and waits for the result` }
          ]
        },
      ],
    },

  ];
}