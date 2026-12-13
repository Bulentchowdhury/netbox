<h1 align="center">Netbox - IPAM and Datacenter Inventory for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Netbox - IPAM, rack elevation, device inventory, VLAN tracking</i></p>

<p align="center"><img src="./assets/cover.png" alt="Netbox on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Install in One Click</h2>

<p align="center">
  <a href="https://bulentchowdhury.github.io/netbox/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Netbox

Netbox is an open-source IP address management and datacenter infrastructure management tool from the NetBox Labs project. It models prefixes, IP addresses, VLANs, racks, devices, and cabling so network and infrastructure teams share one source of truth through a web interface.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2 vCPU | 4 vCPU |
| RAM | 4 GB | 8 GB |
| Network | 100 Mbps wired Ethernet | 1 Gbps Ethernet |
| Storage | 20 GB free disk | 100 GB SSD |
| PostgreSQL | Version 14 | Version 16 |
​
## Recipes

### Recipe 1: Create a prefix and carve it into child subnets

Model an allocated address block and break it into usable subnets.

1. Go to IPAM > Prefixes and click Add.
2. Enter the CIDR (for example 10.20.0.0/16), pick the VRF, and set the status to Active.
3. Save, then open the prefix and click Add Child Prefix.
4. Set the child length, choose the quantity, and confirm the generated subnets.

**Gotcha:** Child prefixes inherit the parent's VRF, so a mismatch silently hides the child from other VRF scoped views.

### Recipe 2: Bulk import devices from a CSV file

Load a rack of switches and servers without typing each record by hand.

1. Go to Devices > Devices and click Import.
2. Download the CSV template and fill columns for name, device role, site, and device type.
3. Upload the file and map each CSV column to the matching Netbox field.
4. Review the preview for validation errors, then confirm the import.

**Gotcha:** Site and device type names must exist before import, or every row fails with a foreign key error.

### Recipe 3: Build a rack elevation with device placements

Place devices into a rack diagram so front and rear positions stay accurate.

1. Open Organization > Racks and select the target rack.
2. Click Add Device and choose the device type and role.
3. Set the start unit and orientation (front or rear), then save.
4. Drag the device in the elevation view to adjust the occupied units.

**Gotcha:** Overlapping placements are rejected only if the device type declares a rack unit height, so set U height on the type first.

### Recipe 4: Assign an IP address to an interface

Link a specific address to a device interface for full traceability.

1. Go to IPAM > IP Addresses and edit or add the address.
2. Under the Assignment section, select the device and interface.
3. Set the address status to Active and save.
4. Open the device to verify the interface now shows the address.
​
**Gotcha:** Marking an address as Primary requires a matching family (IPv4 or IPv6) on that device, else the save is blocked.

### Recipe 5: Create a VLAN and attach it to a prefix

Tie a VLAN to the address space it serves across a site.

1. Go to IPAM > VLANs and click Add.
2. Set the VLAN ID, name, and site, then save.
3. Open the related prefix and add the VLAN under the VLAN assignment field.
4. Verify the VLAN page lists the linked prefix.

**Gotcha:** VLAN IDs are unique per site group, not globally, so the same ID can exist at two sites without conflict.

### Recipe 6: Export an inventory report to CSV

Pull a filtered device list for an audit or handover sheet.

1. Go to Devices > Devices and apply filters such as site and status.
2. Click Export in the table toolbar and pick CSV format.
3. Choose the columns to include and download the file.

**Gotcha:** Exports honor only the visible filters, so clear stale filters before generating the report.

## FAQ

### How does Netbox handle VRF scoping for overlapping addresses?

Prefixes and IP addresses can repeat the same CIDR inside different VRFs. Every lookup, filter, and API call respects the VRF, so keep the VRF set correctly on creation to avoid duplicate-looking records.

### Can I connect Netbox to a live network for discovery?

Netbox itself is a source of truth and does not scan the network. Discovery is done through integrations such as the netbox-discovery plugin or external scripts that push results into the API.

### What happens to child objects when I delete a parent prefix?

Deletion prompts for confirmation and can cascade to child prefixes and assigned IP addresses depending on the configured protection rules. Review dependencies from the object's detail page before deleting.

### How do I back up Netbox data on Windows?

Back up the PostgreSQL database with pg_dump and archive the media directory. Schedule the job with Task Scheduler, and restore both the database dump and media files to keep attachments intact.
​
## Notes
​
Netbox is developed by NetBox Labs and released under the Apache 2.0 license. Windows, PostgreSQL, and any third-party plugins mentioned are trademarks of their respective owners. Feature availability and menu labels can differ between Netbox releases.

<!-- m:3d1812dc3c -->
