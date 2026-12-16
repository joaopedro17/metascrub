// The npm packages built into the app's window (dependencies only; build
// tools aren't shipped), for the installers' license notices and SBOM.
//
//   node scripts/third-party.mjs notices [FILE]  Markdown, after cargo-about's list
//   node scripts/third-party.mjs sbom VERSION    CycloneDX 1.5 JSON
//
// Writes to standard output, or appends the notices to FILE (PowerShell's
// `>>` would write UTF-16).

import { execFileSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import { appendFileSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

function packages() {
  const byLicense = JSON.parse(
    // pnpm is a .cmd file on Windows, which Node runs only through a shell.
    execFileSync("pnpm", ["licenses", "list", "--prod", "--json"], {
      encoding: "utf8",
      shell: process.platform === "win32",
    }),
  );
  const list = [];
  for (const entries of Object.values(byLicense)) {
    for (const entry of entries) {
      entry.versions.forEach((version, i) => {
        list.push({ name: entry.name, version, license: entry.license, path: entry.paths[i] });
      });
    }
  }
  return list.sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
}

// LICENSE, LICENSE-MIT, LICENSE-APACHE-2.0…: every one, a dual license has two.
function licenseTexts(dir) {
  const files = readdirSync(dir)
    .filter((name) => /^(licen[cs]e|copying)/i.test(name))
    .sort();
  if (files.length === 0) {
    throw new Error(`no license file in ${dir}`);
  }
  return files.map((name) => readFileSync(join(dir, name), "utf8").trim());
}

function notices() {
  let out =
    "\n# Frontend packages\n\n" +
    "The app's window is built with the following npm packages. Their licenses are reproduced below.\n";
  for (const pkg of packages()) {
    out += `\n## ${pkg.name} ${pkg.version}\n\nLicense: ${pkg.license}\n`;
    for (const text of licenseTexts(pkg.path)) {
      out += "\n```\n" + text + "\n```\n";
    }
  }
  return out;
}

function sbom(version) {
  const components = packages().map((pkg) => {
    const slash = pkg.name.lastIndexOf("/");
    const component = { type: "library" };
    if (slash > 0) {
      component.group = pkg.name.slice(0, slash);
    }
    component.name = pkg.name.slice(slash + 1);
    component.version = pkg.version;
    component.purl = `pkg:npm/${pkg.name.replace("@", "%40")}@${pkg.version}`;
    component.licenses = /\s/.test(pkg.license)
      ? [{ expression: pkg.license }]
      : [{ license: { id: pkg.license } }];
    return component;
  });
  const bom = {
    bomFormat: "CycloneDX",
    specVersion: "1.5",
    // GitHub's attestation action refuses a CycloneDX file without one.
    serialNumber: `urn:uuid:${randomUUID()}`,
    version: 1,
    metadata: {
      component: { type: "application", name: "metascrub-gui-frontend", version },
    },
    components,
  };
  return JSON.stringify(bom, null, 2) + "\n";
}

const [mode, arg] = process.argv.slice(2);
if (mode === "notices" && arg) {
  appendFileSync(arg, notices());
} else if (mode === "notices") {
  process.stdout.write(notices());
} else if (mode === "sbom" && arg) {
  process.stdout.write(sbom(arg));
} else {
  process.stderr.write("usage: third-party.mjs notices [FILE] | sbom VERSION\n");
  process.exit(2);
}
