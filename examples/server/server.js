// Copyright 2026 Metaversal Corporation
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

// ---------------------------------------------------------------------------
// A local server for all of the examples. It does three jobs on one port:
//
//   http://localhost:8080/          serves the examples folder, so the browser
//                                   can load the fabrics, modules, and models
//   ws://localhost:8080/live        the back end of the live-data example: sends
//                                   the state of the cubes to every viewer
//   ws://localhost:8080/shared      the back end of the shared-space example:
//                                   tells each visitor where the others are
//
// Run it:   npm install   then   npm start
// ---------------------------------------------------------------------------

import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { WebSocketServer } from "ws";

const PORT       = Number (process.env.PORT ?? 8080);
const ROOT       = normalize (fileURLToPath (new URL ("../", import.meta.url)));
const PAYLOAD_MAX = 1024;                 // no client message is longer than this

const MIME =
{
   ".json": "application/json",
   ".msf":  "application/jose",
   ".wasm": "application/wasm",
   ".glb":  "model/gltf-binary",
};

// --- Files -----------------------------------------------------------------

const pServer = createServer (async (Request, Response) =>
{
   try
   {
      const sPath = decodeURIComponent (new URL (Request.url, "http://localhost").pathname);
      const sFile = normalize (join (ROOT, sPath));

      if (!sFile.startsWith (ROOT)  ||  sFile.includes (`${sep}certs${sep}`))
         throw new Error ("outside the served folder");

      const aByte = await readFile (sFile);

      Response.writeHead (200, { "Content-Type": MIME[extname (sFile)] ?? "application/octet-stream", "Cache-Control": "no-cache" });
      Response.end (aByte);
   }
   catch
   {
      Response.writeHead (404).end ("Not found");
   }
});

// --- Live data: the state, which only the server changes ------------------------

const TICK_MS    = 50;                    // 20 updates a second
const CUBE_COUNT = 8;

const aCube = Array.from ({ length: CUBE_COUNT }, (_, nId) => ({ nId, dAngle: (nId / CUBE_COUNT) * 2 * Math.PI, dRadius: 1.5, dTarget: 1.5 }));

function Step (dSeconds)
{
   for (const Cube of aCube)
   {
      Cube.dAngle  += 0.5 * dSeconds;
      Cube.dRadius += (Cube.dTarget - Cube.dRadius) * Math.min (1, 3 * dSeconds);
   }
}

function Scatter ()
{
   for (const Cube of aCube)
      Cube.dTarget = 0.8 + Math.random () * 1.2;
}

function Snapshot ()
{
   return JSON.stringify (
   {
      nViewer: pLive.clients.size,
      aCube:   aCube.map ((Cube) => ({ nId: Cube.nId, dp3Position: [Cube.dRadius * Math.cos (Cube.dAngle), Cube.dRadius * Math.sin (Cube.dAngle), 0.5] })),
   });
}

// Anyone can send anything, so a message that is not JSON is simply null.
function Parse (aByte)
{
   let Message = null;

   try { Message = JSON.parse (aByte.toString ()); } catch { /* not JSON */ }

   return Message;
}

const pLive = new WebSocketServer ({ noServer: true, maxPayload: PAYLOAD_MAX });

pLive.on ("connection", (Socket) =>
{
   Socket.on ("error", () => Socket.terminate ());

   Socket.on ("message", (aByte) =>
   {
      const Message = Parse (aByte);

      if (Message?.sAction === "scatter")
         Scatter ();
   });
});

setInterval (() =>
{
   Step (TICK_MS / 1000);

   if (pLive.clients.size > 0)
   {
      const sState = Snapshot ();

      for (const Socket of pLive.clients)
      {
         if (Socket.readyState === Socket.OPEN)
            Socket.send (sState);
      }
   }
}, TICK_MS);

// --- Shared space: where each visitor is --------------------------------------

const SHARE_MS    = 100;                  // 10 updates a second
const VISITOR_MAX = 32;
const RANGE_MAX   = 1000;                 // metres from the middle

let nNextId = 1;

function IsNumbers (aNumber, nCount, dMax)
{
   return Array.isArray (aNumber)  &&  aNumber.length === nCount  &&  aNumber.every ((d) => Number.isFinite (d)  &&  Math.abs (d) <= dMax);
}

// A pose worth passing on, or null. It is built again from the parts that were
// checked, so nothing else a visitor sent can reach the others.
function Pose_Check (Message)
{
   let Pose = null;

   if (IsNumbers (Message?.dp3Position, 3, RANGE_MAX)  &&  IsNumbers (Message?.dq4Rotation, 4, 1.001)  &&  Math.abs (Math.hypot (...Message.dq4Rotation) - 1) < 0.01)
      Pose = { dp3Position: Message.dp3Position, dq4Rotation: Message.dq4Rotation };

   return Pose;
}

const pShared = new WebSocketServer ({ noServer: true, maxPayload: PAYLOAD_MAX });

pShared.on ("connection", (Socket) =>
{
   Socket.on ("error", () => Socket.terminate ());

   if (pShared.clients.size > VISITOR_MAX)
   {
      Socket.close (1013, "The space is full");
   }
   else
   {
      Socket.nId  = nNextId++;
      Socket.Pose = null;                 // not shown to anyone until it is known

      Socket.on ("message", (aByte) => { Socket.Pose = Pose_Check (Parse (aByte)) ?? Socket.Pose; });
   }
});

setInterval (() =>
{
   const aHere = [...pShared.clients].filter ((Socket) => Socket.readyState === Socket.OPEN);

   for (const Socket of aHere)
   {
      const aVisitor = aHere.filter ((Other) => Other !== Socket  &&  Other.Pose).map ((Other) => ({ nId: Other.nId, Pose: Other.Pose }));

      Socket.send (JSON.stringify ({ aVisitor }));
   }
}, SHARE_MS);

// --- Which back end a connection is for ----------------------------------------

pServer.on ("upgrade", (Request, Stream, aHead) =>
{
   const sPath   = Request.url.split ("?")[0];
   const pTarget = { "/live": pLive, "/shared": pShared }[sPath];

   if (pTarget)
      pTarget.handleUpgrade (Request, Stream, aHead, (Socket) => pTarget.emit ("connection", Socket, Request));
   else Stream.destroy ();
});

pServer.listen (PORT, () => console.log (`Serving the examples. In Rubidium, open http://localhost:${PORT}/stool.json`));
