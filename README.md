# TRIAS Public Transport Monitor

A small webserver that displays departures of trams, buses, and trains.
This is a personal project, so it may not work with all TRIAS endpoints.

The target endpoint was "Verbund Linie Steiermark".
To use it, you will have to send them an e-mail and accept their usage conditions.
See [here](https://www.verbundlinie.at/de/kundenservice/weitere-infostellen/faqs-hilfe?view=article&id=1218) for more information.

> [!NOTE]
> The website layout was made specifically for a small tablet.
> It may not scale well to other display sizes, but you can try to adjust the zoom level on your browser.

## Example Output

![Example output for Graz Hauptbahnhof](assets/departures_example.png)

## Setup

You can either fetch a release or you can build the project from source with:

```bash
cargo build --release
```

After retrieving the endpoint URL, use the `--query` command to search for your stop.
Let's say you want to replicate the example image above:

```bash
trias_tram_monitor -t "http://api_url.com" --query "Graz Hauptbahnhof"
```

This should yield a list of possible options, in this case:

```
Results:
- Graz, Hauptbahnhof => at:46:3040
- Graz, Daungasse/Hauptbahnhof => at:46:4172
```

The important part is the stop point reference after the arrow.
Copy this value and use it for the `stop-point-ref` argument:

```bash
trias_tram_monitor -t "http://api_url.com" --stop-point-ref "at:46:3040"
```

The server should start, and you can open the link in your browser.
By default, it is served on port 3000 (http://localhost:3000), but this can be changed with the `-p` argument.
For this specific stop, the departure list is quite long.
Therefore, use the include filter to only show the departures relevant for you:

```bash
trias_tram_monitor -t "http://api_url.com" -s "at:46:3040" -i "1,S3,62"
```

A few more configuration options are available, see `--help` for more info.

## References

- [Public Transport Departures (ha-departures)](https://github.com/alex-jung/ha-departures) - The main source of inspiration for the layout.
- [List of TRIAS providers](https://github.com/andaryjo/trias-client/blob/main/docs/PROVIDERS.md) - Test with VVO provider.
- [VDV Specifications](https://www.vdv.de/ip-kom-oev.aspx) - Ground-truth for the XML specifications.
