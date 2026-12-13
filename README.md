<h1 align="center">Proxyman - HTTP/HTTPS Traffic Debugger on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat" alt="Version v1.0"></p>
​
<p align="center"><i>Proxyman - HTTP debugger, HTTPS interception, API traffic inspector, network debugging</i></p>

<p align="center"><img src="./assets/cover.png" alt="Proxyman on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://abdullahwang.github.io/proxyman/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Proxyman

Proxyman is a native HTTP and HTTPS debugging proxy from Proxyman LLC. It captures traffic from browsers, desktop apps, and devices on Windows, letting you inspect requests and responses and rewrite them in flight.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Any Ethernet or Wi-Fi adapter | Wired connection for high-volume capture |
| Storage | 300 MB free | 1 GB free for logs and sessions |
| Proxy support | System proxy or manual HTTP proxy config | Certificate installed for HTTPS decryption |

## Recipes

### Recipe 1: Capture HTTPS traffic from a desktop app

Decrypt and inspect encrypted requests coming from a native Windows application.

1. Open Proxyman and click **Certificate** in the toolbar, then **Install Certificate on this Mac/PC** and follow the Windows prompt to trust the Proxyman root CA.
2. Enable the **Set as System Proxy** toggle in the toolbar so Windows routes traffic through Proxyman.
3. Launch the target app and perform the action you want to inspect.
4. Watch requests populate in the left sidebar, then click one to view headers and body in the inspector.
5. Click **Stop Recording** when finished and turn off the system proxy toggle.
​
**Gotcha:** Apps that pin certificates will still refuse the connection; you must disable pinning in the app or use SSL pinning bypass tooling.

### Recipe 2: Filter the request list to one domain

Cut noise so only the host you care about stays visible.

1. In the request list toolbar, click the **Filter** field.
2. Type the domain, for example `api.example.com`, and press Enter.
3. Add a second filter by clicking the **+** next to the filter bar and choosing method or status code.
4. Clear filters by clicking the **x** on each filter chip.

**Gotcha:** Filters match against the full URL, so a partial domain like `example` also catches `example.org`; anchor with the full host to avoid this.

### Recipe 3: Rewrite a response with a Map Local rule

Serve a local JSON or text file in place of a real server response.

1. Select the target request, right-click it, and choose **Tools > Map Local**.
2. In the dialog, set the status code and pick the local file to return, for example a saved `response.json`.
3. Confirm the rule appears under **Tools > Map Local** with its toggle on.
4. Re-trigger the request in the app and check the response body uses your file.

**Gotcha:** Map Local matches on the URL pattern you saved, so a query string change can make the rule silently miss; use a wildcard pattern.

### Recipe 4: Breakpoint a request and edit it before sending

Pause a request mid-flight to change headers or the body manually.

1. Right-click the request and choose **Tools > Breakpoint**.
2. Edit the pattern in the Breakpoint dialog to scope it to this endpoint only.
3. Re-run the action that fires the request; Proxyman pauses and opens an editor.
4. Modify the header or body, then click **Execute** to forward the edited request.

**Gotcha:** Breakpoints pause the whole flow, so a client with a short timeout may error out while you are still editing.

### Recipe 5: Throttle the connection to test slow networks

Simulate a slow link to see how the app behaves under latency.

1. Open **Tools > Network Conditions** from the menu bar.
2. Pick a preset such as 3G or DSL, or set custom download, upload, and latency values.
3. Leave the panel enabled and reproduce the scenario in your app.
4. Disable the preset when done to restore full speed.

**Gotcha:** Throttling applies to all traffic through the proxy, including other apps, so expect unrelated slowdowns while it is active.

### Recipe 6: Export a session and reopen it later
​
Save captured traffic to a file so you can review or share it later.
​
1. Select the requests you want, or press Ctrl+A in the list to take all of them.
2. Choose **File > Export** and pick the Proxyman session format.
3. Name the file and save it to disk.
4. To review, use **File > Open** and load the saved session back into the app.

**Gotcha:** Exported sessions include headers and bodies, so strip cookies and auth tokens before sharing outside your team.

## FAQ

### How do I inspect traffic from a mobile device through Proxyman?
Enable the proxy listener on your LAN interface, set the device Wi-Fi proxy to your PC's IP and the Proxyman port, then install the Proxyman CA certificate on the device.

### Does Proxyman support WebSocket traffic?
Yes. WebSocket frames appear as their own entries in the request list, and you can open them to view individual messages.

### Can I undo or edit a Map Local or Breakpoint rule later?
Yes. Open the relevant tool from the **Tools** menu, select the rule, and edit or delete it; changes take effect immediately.

### Why do some HTTPS requests show as CONNECT with no body?
Those connections were not decrypted. Either the certificate is not trusted for that app or the host is excluded from SSL proxying in the SSL Proxying settings.

## Notes

Proxyman is a commercial product of Proxyman LLC. Windows, macOS, and any third-party application names mentioned are trademarks of their respective owners. Feature names and menu labels reflect the current Proxyman Windows release and may change between versions.

<!-- m:e1d7c9fab3 -->
