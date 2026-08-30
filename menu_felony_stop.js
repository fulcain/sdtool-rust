function menuFelonyStop() {
    return [
        {
            icon: "1",
            name: '<i class="fa-solid fa-bullhorn"></i> Pull the vehicle over!',
            actions: [{ send: "/m Pull the vehicle over!." }],
        },
        {
            icon: "2",
            name: '<i class="fa-solid fa-bullhorn"></i> Engine off, remain seated',
            actions: [{ send: "/m Engine off, remain seated." }],
        },
        {
            icon: "3",
            name: '<i class="fa-solid fa-bullhorn"></i> Remove keys and throw them',
            actions: [
                {
                    send: "/m Driver, take your keys out of the ignition and toss them out of the window.",
                },
            ],
        },
        {
            icon: "4",
            name: '<i class="fa-solid fa-bullhorn"></i> Hands out the window, open the door',
            actions: [
                {
                    send: "/m Driver, place both hands outside of the window. Reach down and open the door with your right hand.",
                },
            ],
        },
        {
            icon: "5",
            name: '<i class="fa-solid fa-bullhorn"></i> Exit the vehicle, face away',
            actions: [
                {
                    send: "/m Driver, exit the vehicle slowly. No sudden movements and keep your hands in the air. Face away from us at all times.",
                },
            ],
        },
        {
            icon: "6",
            name: '<i class="fa-solid fa-bullhorn"></i> Lift shirt, turn around',
            actions: [
                { send: "/m Grab your shirt by the neck, lift it high, and turn around a full 360 so we can see your waistline." }
            ],
        },
        {
            icon: "6.5",
            name: '/do Are any weapons visible?',
            actions: [
                { send: "/do Are any weapons visible?" },
            ],
        },
        {
            icon: "7",
            name: '<i class="fa-solid fa-bullhorn"></i> Walk backwards to my voice',
            actions: [
                {
                    send: "/m Walk backwards towards my voice until you are told to stop.",
                },
            ],
        },
        {
            icon: "8",
            name: '<i class="fa-solid fa-bullhorn"></i> Stop where you are',
            actions: [
                {
                    send: "/m Stop! Get on your knees with your feet crossed, your hands behind your head and interlock your fingers.",
                },
            ],
        },
        {
            icon: "9",
            name: '<i class="fa-solid fa-bullhorn"></i> Occupants, hands out the vehicle',
            actions: [
                {
                    send: "/m Occupants of the vehicle, show us both of your hands out of the window.",
                },
            ],
        },
    ];
}