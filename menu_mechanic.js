function menuMechanic() {
    if (settings.sib != 'rimmer') return;

    return {
        icon: '<i class="fa-solid fa-wrench"></i>',
        name: "Mechanic",
        menu: [
            {
                icon: '<i class="fa-solid fa-solid fa-keyboard"></i>',
                name: 'Mechoffer: Repair (0)',
                actions: [{ send: `/mechoffer 1 0` }]
            },
            {
                icon: '<i class="fa-solid fa-solid fa-keyboard"></i>',
                name: 'Mechoffer: Repair (250)',
                actions: [{ send: `/mechoffer 1 250` }]
            },
            {
                icon: '<i class="fa-solid fa-solid fa-keyboard"></i>',
                name: 'Mechoffer: Repair (500)',
                actions: [{ send: `/mechoffer 1 500` }]
            },
            {
                icon: '<i class="fa-solid fa-solid fa-keyboard"></i>',
                name: 'Send the invoice',
                actions: [{ send: `/me sends across the invoice` }]
            },
            {
                icon: '<i class="fa-solid fa-solid fa-wrench"></i>',
                name: '/mechservice',
                actions: [{ send: `/mechservice` }]
            },
            {
                icon: '<i class="fa-solid fa-solid fa-wrench"></i>',
                name: 'Repair: Air Filter',
                menu: [
                    {
                        icon: '1',
                        name: 'Open the hood and locate the filter',
                        actions: [{ send: `/melow opens the hood and looks for the air filter housing` }]
                    },
                    {
                        icon: '2',
                        name: 'Remove old filter',
                        actions: [{ send: `/melow begins to dismantle the housing, unclipping the air filter, removing it and setting it aside` }]
                    },
                    {
                        icon: '3',
                        name: 'Insert new filter',
                        actions: [{ send: `/melow unwraps the new air filter, inserting it and clipping it in to place` }]
                    },
                    {
                        icon: '4',
                        name: 'Assemble housing',
                        actions: [{ send: `/melow assembles the housing and closes the hood` }]
                    },
                ]
            },
            {
                icon: '<i class="fa-solid fa-solid fa-wrench"></i>',
                name: 'Repair: Brake Pads',
                menu: [
                    {
                        icon: '1',
                        name: 'Jack the vehicle',
                        actions: [{ send: `/melow jacks the vehicle up and puts it on jack stands` }]
                    },
                    {
                        icon: '2',
                        name: 'Remove wheels',
                        actions: [{ send: `/melow begins to remove the wheels from the vehicle, unbolting the calipers as he goes along` }]
                    },
                    {
                        icon: '3',
                        name: 'Install new pads',
                        actions: [{ send: `/melow grabs a brush, cleans the brakets, then installs new pads` }]
                    },
                    {
                        icon: '4',
                        name: 'Compress calipers',
                        actions: [{ send: `/melow compresses the calipers over the new pads and fits the wheels back to the vehicle` }]
                    },
                    {
                        icon: '5',
                        name: 'Lower the vehicle',
                        actions: [{ send: `/melow removes the jack stands and lowers the vehicle` }]
                    },
                ]
            },
            {
                icon: '<i class="fa-solid fa-solid fa-wrench"></i>',
                name: 'Repair: Tyre Change',
                menu: [
                    {
                        icon: '1',
                        name: 'Jack the vehicle',
                        actions: [{ send: `/melow jacks the vehicle up and puts it on jack stands` }]
                    },
                    {
                        icon: '2',
                        name: 'Remove wheels',
                        actions: [{ send: `/melow uses the wheelgun to remove the wheels` }]
                    },
                    {
                        icon: '3',
                        name: 'Replace tyre',
                        actions: [{ send: `/melow defaltes the tyres, taking them off, putting on new tyres and inflating them` }]
                    },
                    {
                        icon: '4',
                        name: 'Refit wheels',
                        actions: [{ send: `/melow fits the wheels back on and lowers the vehicle off the jack stands` }]
                    }
                ]
            },
        ]
    };
}
