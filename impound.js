function getImpoundReport(data) {

    let formattedDate = getFormattedDate();
    // let extractedInfo = getMdcInfo(data.impound_mdc);

    return `[img]https://i.imgur.com/MOJnM5B.png[/img]
[divbox=white]
[size=115]IMPOUND REPORT[/size]

[hr]
[list=none][b][size=115]DEPUTY DETAILS[/size][/b]
[list=none]
[b]Full Name:[/b] ${data.name}
[b]Badge Number:[/b] ${data.badge}
[b]Callsign:[/b] ${data.active_callsign}
[/list]

[b][size=115]VEHICLE DETAILS[/size][/b]
[list=none]
[b]Vehicle Model:[/b] ${data.impound_vehicle_model ? data.impound_vehicle_model : 'not set'}
[b]Vehicle Color:[/b] ${data.impound_vehicle_colour}
[b]License Plate:[/b] ${data.impound_vehicle_plate ? data.impound_vehicle_plate : 'not set'}
[b]Vehicle VIN:[/b] ${data.impound_vehicle_vin ? data.impound_vehicle_vin : 'not set'}
[b]Vehicle Owner:[/b] ${data.impound_vehicle_owner ? data.impound_vehicle_owner.replace('_', ' ') : 'not set'} (#${data.impound_vehicle_owner_number ? data.impound_vehicle_owner_number : 'n/a'})
[b]Miscelleanous Details:[/b] ${data.impound_vehicle_condition}
[/list]

[b][size=115]IMPOUND DETAILS[/size][/b]
[list=none]
[b]Date and Time:[/b] ${formattedDate}
[b]Location:[/b] ${data.impound_location}
[b]Brief Statement of Impounding Reason:[/b] ${data.impound_reason}
[b]Deputies Involved:[/b] ${data.impound_deputies}
[b]Documented Evidence:[/b]
[img]${data.impound_image_url}[/img]
[/list][/list]


[hr][/hr]
[/divbox]
[img]https://i.imgur.com/PTqp5LP.png[/img]`;
}