# Sacred · Open Internet

[Русский](README.ru.md)

Experimental browser co-op for 2–4 players in the Ancaria campaign on Bronze or Silver. The protocol is incompatible with the original Sacred.exe and GameServer.exe.

## Test a session

1. Follow the [setup guide](../README.md) on both computers. On one computer use separate Chrome profiles. Two tabs share storage and only one can write.
2. Open multiplayer in the launcher or select Multiplayer → Open Internet in the game. Choose a name and class or an exported character.
3. The host chooses a room name, difficulty, capacity and optional password. Guests enter the password before clicking the room name. When all guests are ready, the host starts the game.
4. Move apart if heroes overlap. Teleport to the host outdoors. Indoors you may arrive on a different floor. Save on each computer and wait for the timestamp. Leave through the co-op panel to save on exit.
5. To resume, the host selects the hero marked **World** and continues that world. Guests select their own network heroes. Keep the same browser profile, host and port.

## What is shared

The [Sacred Gold manual](https://sacred-tribute.com/archive/SACRED/SACRED1/Documents/Manuals/English/Gold/gold_manual.pdf#page=10) describes the original modes. This build shares hero models, positions, health and hits on preplaced NPCs matched by ID and proximity. Only the host restores the world. Guests import their heroes into local simulations. Quests, AI, spawns, loot, trades and experience can diverge. Underworld co-op, PvP, free play, LAN and closed servers are unavailable.

## Storage and transport

IndexedDB stores each checkpoint in one transaction in sacred-world/files. Heroes use profile/party/NET{id}.ron. The host also writes profile/saves/NET{id}.sav. Autosave runs every 90 seconds during play. Temporary import slot 08 leaves slots 00–07 intact. The server receives no saves.

Run npm ci and node server.cjs here with Node.js 20+. Proxy 127.0.0.1:3047/sacred-v1 through HTTPS with WebSocket upgrades. Configure PORT and space-separated ORIGINS. Set the test endpoint in web/party.js. Install Python websockets and run python test.py with the WebSocket URL as its argument.

JSON messages include create, join, ready, start, leave and chat. Clients send pos about 13 times per second and hit on impact. The relay assigns IDs, checks membership, passwords, readiness and limits, and forwards events within the room. Rooms disappear when the host disconnects. Players must trust each other.
