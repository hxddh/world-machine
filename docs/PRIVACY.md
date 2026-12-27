# Privacy

World Machine has no account, no telemetry, no crash reporting service and no AI. Your harbour is a file on your computer ([where](INSTALL.md#updating)), and nothing of it is uploaded.

**In a browser.** The web page keeps your harbour, and itself, in that browser's own storage, and sends nothing. GitHub serves the page, and sees your IP address as any site does. Clearing the site's data deletes it. A link that puts something in a friend's sea says which scene it is, where it happened and in which season, and nothing else, and a browser does not send that part of an address to the site.

**The update check.** Each time it starts, the app asks `api.github.com` for the latest release, as a browser does when it opens the Releases page. GitHub sees your IP address and the app's version. If there is a newer release, the settings say so; nothing is downloaded by itself. Start the app with the environment variable `WORLD_MACHINE_NO_UPDATE_CHECK=1` to turn this off.

**Links you click.** *Report a problem* and *Download* open GitHub in your browser.

**Crashes.** If the app stops by itself, it writes what went wrong to a text file in its log folder. Nobody is sent it but by you.
