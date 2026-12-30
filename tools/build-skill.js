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
// Fills skills/spatial-fabrics from the docs and examples, so that the skill
// works by itself once someone copies the folder out of this repository.
//
//    node tools/build-skill.js            writes the files
//    node tools/build-skill.js --check    changes nothing; exits 1 if any is old
//
// SKILL.md and scripts/serve.js are written by hand. Everything else in the
// folder comes from here. Run it after changing any page listed in PAGES, the
// validator, or the map module.
// ---------------------------------------------------------------------------

const { existsSync, mkdirSync, readFileSync, writeFileSync } = require ("node:fs");
const { dirname, join, posix } = require ("node:path");

const ROOT  = join (__dirname, "..");
const SKILL = join (ROOT, "skills", "spatial-fabrics");
const WEB   = "https://github.com/MetaversalCorp/SneezeDoc/blob/main/";

// Page in docs/ -> file in the skill's reference/ folder.
const PAGES =
{
   "fabrics/ai-guide.md":     "ai-guide.md",
   "fabrics/panels.md":       "panels.md",
   "fabrics/real-time.md":    "real-time.md",
   "fabrics/testing.md":      "testing.md",
   "fabrics/publishing.md":   "publishing.md",
   "spec/msf-fabric-file.md": "fabric-file.md",
   "spec/msf-node-tree.md":   "node-tree.md",
};

const COPIES =
{
   "tools/validate-fabric.js":     "scripts/validate-fabric.js",
   "examples/wasm/map.wasm":       "template/wasm/map.wasm",
   "examples/assets/Stool.glb":    "template/assets/Stool.glb",
   "examples/assets/ColorCube.glb": "template/assets/ColorCube.glb",
};

const Text = (sFile) => readFileSync (join (ROOT, sFile), "utf8").replace (/\r\n/g, "\n");

// A link to a page the skill carries stays local. Any other goes to the web.
function Page (sPage)
{
   // The validator has another folder here. Web addresses that name it stay as they are.
   const sBody = Text (`docs/${sPage}`).replace (/^---\n[\s\S]*?\n---\n+/, "").replace (/(?<!\/)\btools\/validate-fabric\.js/g, "scripts/validate-fabric.js");

   return sBody.replace (/\]\((?!https?:|#|mailto:)([^)#\s]+)(#[^)\s]*)?\)/g, (_, sTarget, sAnchor = "") =>
   {
      const sPath = posix.normalize (posix.join (posix.dirname (sPage), sTarget));

      return `](${PAGES[sPath] ?? `${WEB}docs/${sPath}`}${sAnchor})`;
   });
}

// The first code block of a language in the AI guide.
function Block (sLanguage)
{
   return Text ("docs/fabrics/ai-guide.md").match (new RegExp ("```" + sLanguage + "\\n([\\s\\S]*?)```"))[1];
}

function Module_Fabric ()
{
   const jFabric = JSON.parse (Block ("json"));

   return Block ("json").replace (jFabric.Container, `${jFabric.Container}-module`).replace ("wasm/map.wasm", "wasm/garden.wasm").replace (/"Data":\n[\s\S]*$/, "\"Data\": {}\n}\n");
}

const umpFile = new Map ();

for (const [sPage, sName] of Object.entries (PAGES))
   umpFile.set (`reference/${sName}`, Buffer.from (Page (sPage)));

for (const [sFrom, sTo] of Object.entries (COPIES))
   umpFile.set (sTo, /\.(wasm|glb)$/.test (sFrom) ? readFileSync (join (ROOT, sFrom)) : Buffer.from (Text (sFrom)));

umpFile.set ("template/scene.json",             Buffer.from (Block ("json")));
umpFile.set ("template/module.json",            Buffer.from (Module_Fabric ()));
umpFile.set ("template/wasm/garden/Cargo.toml", Buffer.from (Block ("toml")));
umpFile.set ("template/wasm/garden/src/lib.rs", Buffer.from (Block ("rust")));

const bCheck = process.argv.includes ("--check");
let   nOld   = 0;

for (const [sName, aByte] of umpFile)
{
   const sFile = join (SKILL, sName);
   const bText = !/\.(wasm|glb)$/.test (sName);
   const aNow  = existsSync (sFile) ? readFileSync (sFile) : null;

   // Git may have changed the line endings of a text file. That is not a change.
   const bSame = aNow !== null  &&  (bText ? aNow.toString ("utf8").replace (/\r\n/g, "\n") === aByte.toString ("utf8") : aNow.equals (aByte));

   if (!bSame)
   {
      nOld++;
      console.log (`${bCheck ? "old" : "wrote"}  ${sName}`);

      if (!bCheck)
      {
         mkdirSync (dirname (sFile), { recursive: true });
         writeFileSync (sFile, aByte);
      }
   }
}

console.log (`${umpFile.size} files, ${nOld} ${bCheck ? "out of date" : "written"}`);

if (bCheck  &&  nOld > 0)
   process.exitCode = 1;
