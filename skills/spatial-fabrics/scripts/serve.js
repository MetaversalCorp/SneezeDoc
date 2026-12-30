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
// Serves a folder to a browser on this computer, for testing a fabric.
//
//    node serve.js [folder] [port]        the current folder, on port 8080
//
// Needs Node 18 or later and nothing else. Only this computer can reach it. It
// does not serve files or folders whose names start with a dot.
// ---------------------------------------------------------------------------

const { createServer }         = require ("node:http");
const { readFile, readdir }    = require ("node:fs/promises");
const { extname, join, resolve, sep } = require ("node:path");

const ROOT = resolve (process.argv[2] ?? ".");
const PORT = Number (process.argv[3] ?? 8080);

const MIME =
{
   ".json": "application/json",
   ".msf":  "application/jose",
   ".wasm": "application/wasm",
   ".glb":  "model/gltf-binary",
   ".gltf": "model/gltf+json",
   ".png":  "image/png",
   ".jpg":  "image/jpeg",
};

const pServer = createServer (async (Request, Response) =>
{
   let nStatus = 404;
   let sType   = "text/plain";
   let Body    = "Not found";

   try
   {
      const sPath = decodeURIComponent (new URL (Request.url, "http://localhost").pathname);
      const sFile = resolve (join (ROOT, sPath));

      if (sFile.startsWith (ROOT + sep)  &&  !/[\\/]\./.test (sPath))
      {
         Body    = await readFile (sFile);
         sType   = MIME[extname (sFile).toLowerCase ()] ?? "application/octet-stream";
         nStatus = 200;
      }
   }
   catch { /* no such file: 404 */ }

   Response.writeHead (nStatus, { "Content-Type": sType, "Cache-Control": "no-cache" });
   Response.end (Body);

   console.log (`${nStatus} ${Request.url}`);
});

pServer.on ("error", (Error) =>
{
   console.error (Error.code === "EADDRINUSE" ? `Port ${PORT} is in use. Give another: node serve.js <folder> 8081` : Error.message);
   process.exitCode = 1;
});

pServer.listen (PORT, "127.0.0.1", async () =>
{
   const asFabric = (await readdir (ROOT)).filter ((sName) => /\.(json|msf)$/i.test (sName)  &&  !/^(package|package-lock|tsconfig)\.json$/i.test (sName));

   console.log (`Serving ${ROOT}. In Rubidium, open:`);

   for (const sName of asFabric)
      console.log (`   http://localhost:${PORT}/${encodeURIComponent (sName)}`);
});
