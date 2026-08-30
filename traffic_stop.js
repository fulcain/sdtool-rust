function getTrafficStopReport(data) {
    let citation = citations.find(
        (c) => c.name === data.traffic_stop_citation
    );

    let formattedDate = getFormattedDate();

    let outcome = `[list]`;
    if (data.traffic_stop_citation === "Verbal Warning") {
        outcome += `[*] Issued: Verbal Warning.`;
    } else {
        outcome += `[*] Issued Citation: ${data.traffic_stop_citation}.`;
        outcome += `[*] Fine: $${citation.fine}.`;
        outcome += `[*] Demerit Applied: ${(data.traffic_stop_apply_demerit && citation.demerit ? 'Yes' : 'No')}.`;
        outcome += data.traffic_stop_apply_demerit && citation.demerit && data.traffic_stop_demerits ? `[*] New Total Demerits: ${(parseInt(settings.traffic_stop_demerits) + 1)}.` : '';
        outcome += data.traffic_stop_apply_demerit && citation.demerit && data.traffic_stop_demerits ? `[*] License Suspended: ${(citation.demerit > 0 && (parseInt(settings.traffic_stop_demerits) + 1) % citation.demerit === 0 ? 'Yes' : 'No')}.` : '';
    }
    outcome += `[/list]`;

    let reason = data.traffic_stop_reason ?? citation.reason;

    return `[img]https://i.imgur.com/a3aDjGi.png[/img][divbox=white]
[img]https://i.imgur.com/nbsW4gJ.png[/img][aligntable=right,0,0,0,0,0,0][right][font=Arial][b]
[size=150]Los Santos County Sheriff's Department[/size][/b]
[size=140]"[i]A TRADITION OF SERVICE[/i]"[/size][/font][/right][/aligntable]
[hr]
[list=none][b][size=115]TRAFFIC STOP DETAILS[/size][/b]
[list=none]
[b]Location[/b]: ${data.traffic_stop_location}
[b]Reason for Stop[/b]: ${reason}
[b]Approx. Time and Date[/b]: ${formattedDate}
[b]Traffic Stop Outcome[/b]: ${outcome}
[/list]

[hr]

[b][size=115]VEHICLE DETAILS[/size][/b]
[list=none]
[b]Vehicle Driver[/b]: ${data.traffic_stop_ro.replace('_', ' ')}
[b]Vehicle Owner[/b]: ${data.traffic_stop_ro.replace('_', ' ')} (#${data.traffic_stop_ro_number ?? 'n/a'})
[b]License Plate[/b]: ${data.traffic_stop_plate}
[b]Vehicle VIN[/b]: ${data.traffic_stop_vin}
[b]Vehicle Model[/b]: ${data.traffic_stop_vehicle}
[b]Vehicle Color[/b]: ${settings.traffic_stop_colour}
[b]Occupants(If Applicable)[/b]: ${settings.traffic_stop_occupants}
[/list]

[/divbox]
[lssdfooter][/lssdfooter]`;
}