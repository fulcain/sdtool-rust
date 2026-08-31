function menuBLS() {
    let menu = {
        icon: '<i class="fa-solid fa-suitcase-medical"></i>',
        name: "BLS Kit",
        menu: [
            {
                icon: "1",
                name: "Grab BLS kit from cruiser trunk",
                actions: [
                    {
                        send: "/melow grabs a BLS kit from the trunk of the cruiser",
                        delay: 1500,
                        send: "/panim medbag"
                    },
                ],
            },
            {
                icon: "2",
                name: "Set the BLS kit down",
                actions: [
                    { send: "/melow sets the BLS kit on the ground" },
                    { delay: 1500 },
                    { send: "/blockade bls" },
                ],
            },
            {
                icon: "3",
                name: "Inspect injuries",
                actions: [
                    { send: "/anim medic" },
                    { delay: 1500 },
                    { send: "/melow closely inspects you for any obvious injuries" },
                    { delay: 3500 },
                    { send: "/dolow What would I see?" },
                ],
            },
            {
                icon: "4",
                name: "Pick the BLS kit up",
                actions: [
                    { send: "/melow picks the BLS kit up off the ground" },
                    { delay: 1500 },
                    { send: "/removeblockade" },
                ],
            },
            {
                icon: "5",
                name: "Put the BLS kit back in the cruiser",
                actions: [
                    { send: "/melow puts the BLS kit back in the trunk of the cruiser" },
                ],
            },
        ],
    };

    // Conditionally add extra menu for GSW if 'settings.sib' is 'rimmer'
    if (settings.sib === 'rimmer') {
        menu.menu.push({
            icon: '<i class="fa-solid fa-gun"></i>',
            name: "Gun Shot Wounds",
            menu: [
                {
                    icon: "1",
                    name: "Hemostatic Powder",
                    actions: [
                        { send: "/melow takes some hemostatic powder from the BLS kit and pours it into the wounds" }
                    ],
                },
                {
                    icon: "2",
                    name: "Gauze Pads",
                    actions: [
                        { send: "/melow then takes some gauze pads and begins to apply them firmly to the GSWs" }
                    ],
                },
                {
                    icon: "3",
                    name: "Bandages",
                    actions: [
                        { send: "/melow takes some bandages, wrapping the gauze pad several times and securing it tightly" }
                    ],
                },
                {
                    icon: "4",
                    name: "Would this help?",
                    actions: [
                        { send: "/dolow Would this help?" }
                    ],
                },
            ]
        });
    }

    return menu;
}
