$id-1891053258346579
title: Open and sync the storage root directory
date: 2026/11/26
source: @ottojung
kind: requirement

open_directory(".") must return a directory descriptor for the selected
storage root itself. sync on that descriptor requests directory
durability using the same semantics as other directory descriptors, so
software can durably commit creation, deletion and rename of top-level
entries. No new kernel function is needed.

Resolve the selected virtual storage root directly. The rule defines storage
addressing, not authorization or resource policy. See userland-resource-metering.md.
