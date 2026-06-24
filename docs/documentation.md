<!-- Source: https://slurm.schedmd.com/documentation.html -->

# Documentation

**NOTE: This documentation is for Slurm version 26.05.  
Documentation for older versions of Slurm are distributed with the source, or
may be found in the [archive](https://slurm.schedmd.com/archive/).**

## Slurm Users

- [Quick Start User Guide](https://slurm.schedmd.com/quickstart.html)
- [Command/option Summary (two pages)](https://slurm.schedmd.com/pdfs/summary.pdf)
- [Man Pages](https://slurm.schedmd.com/man_index.html)
- [Rosetta Stone of Workload Managers](https://slurm.schedmd.com/rosetta.html)
- [Job Array Support](https://slurm.schedmd.com/job_array.html)
- [Heterogeneous Job Support](https://slurm.schedmd.com/heterogeneous_jobs.html)
- [CPU Management User and Administrator Guide](https://slurm.schedmd.com/cpu_management.html)
- [MPI and UPC Users Guide](https://slurm.schedmd.com/mpi_guide.html)
- [Support for Multi-core/Multi-threaded Architectures](https://slurm.schedmd.com/mc_support.html)
- [Multi-Cluster Operation](https://slurm.schedmd.com/multi_cluster.html)
- [Profiling Using HDF5 User Guide](https://slurm.schedmd.com/hdf5_profile_user_guide.html)
- [Job Reason Codes](https://slurm.schedmd.com/job_reason_codes.html)
- [Job State Codes](https://slurm.schedmd.com/job_state_codes.html)
- [Job Exit Codes](https://slurm.schedmd.com/job_exit_code.html)
- [Resource Binding](https://slurm.schedmd.com/resource_binding.html)

## Slurm Administrators

- [Quick Start Administrator Guide](https://slurm.schedmd.com/quickstart_admin.html)
- [Upgrade Guide](https://slurm.schedmd.com/upgrades.html)
- [Accounting](https://slurm.schedmd.com/accounting.html)
- [Advanced Resource Reservation Guide](https://slurm.schedmd.com/reservations.html)
- [Authentication Plugins](https://slurm.schedmd.com/authentication.html)
- [Burst Buffer Guide](https://slurm.schedmd.com/burst_buffer.html)
- [Cgroups Guide](https://slurm.schedmd.com/cgroups.html)
- ["Configless" Slurm Operation](https://slurm.schedmd.com/configless_slurm.html)
- [Configuration Tool (Full version)](https://slurm.schedmd.com/configurator.html)
- [Configuration Tool (Simplified version)](https://slurm.schedmd.com/configurator.easy.html)
- [Containers](https://slurm.schedmd.com/containers.html)
- [CPU Management User and Administrator Guide](https://slurm.schedmd.com/cpu_management.html)
- [Dynamic Nodes](https://slurm.schedmd.com/dynamic_nodes.html)
- [Elasticsearch Guide](https://slurm.schedmd.com/elasticsearch.html)
- [Job Completion Kafka plugin Guide](https://slurm.schedmd.com/jobcomp_kafka.html)
- [JSON Web Tokens Authentication](https://slurm.schedmd.com/jwt.html)
- [Federated Scheduling Guide](https://slurm.schedmd.com/federation.html)
- [Job Containment (SSH Session Control) with pam\_slurm\_adopt](https://slurm.schedmd.com/pam_slurm_adopt.html)
- [Kubernetes Guide](https://slurm.schedmd.com/kubernetes.html)
- [Large Cluster Administration Guide](https://slurm.schedmd.com/big_sys.html)
- [License Management](https://slurm.schedmd.com/licenses.html)
- [Hierarchical Resources (HRES)](https://slurm.schedmd.com/hres.html) (in Beta)
- [Multi-Category Security (MCS) Guide](https://slurm.schedmd.com/mcs.html)
- [Name Service Caching Through NSS Slurm](https://slurm.schedmd.com/nss_slurm.html)
- [Namespace Plugins (replaces job\_container plugins)](https://slurm.schedmd.com/namespace.html)
- [Network Configuration Guide](https://slurm.schedmd.com/network.html)
- [OpenAPI Plugin Release Notes](https://slurm.schedmd.com/openapi_release_notes.html)
- [Power Saving Guide (power down idle nodes)](https://slurm.schedmd.com/power_save.html)
- [Prolog and Epilog Guide](https://slurm.schedmd.com/prolog_epilog.html)
- Slurm REST API
  - [Quick Start Guide](https://slurm.schedmd.com/rest_quickstart.html)
  - [API Details](https://slurm.schedmd.com/rest.html)
  - [API Methods and Models](https://slurm.schedmd.com/rest_api.html)
  - [Client Guide](https://slurm.schedmd.com/rest_clients.html)
- [Slurm SELinux Context Management](https://slurm.schedmd.com/selinux.html)
- [Troubleshooting Guide](https://slurm.schedmd.com/troubleshoot.html)
- [User Permissions](https://slurm.schedmd.com/user_permissions.html)
- [WCKey Management](https://slurm.schedmd.com/wckey.html)
- Workload Prioritization
  - [Multifactor Job Priority](https://slurm.schedmd.com/priority_multifactor.html)
  - [Classic Fairshare Algorithm](https://slurm.schedmd.com/classic_fair_share.html)
  - [Depth-Oblivious Fair-share Factor](https://slurm.schedmd.com/priority_multifactor3.html)
  - [Fair Tree Fairshare Algorithm](https://slurm.schedmd.com/fair_tree.html)
- Slurm Scheduling
  - [Scheduling Configuration Guide](https://slurm.schedmd.com/sched_config.html)
  - [Consumable Resources Guide](https://slurm.schedmd.com/cons_tres.html)
  - [Core Specialization](https://slurm.schedmd.com/core_spec.html)
  - [Gang Scheduling](https://slurm.schedmd.com/gang_scheduling.html)
  - [Generic Resource (GRES) Scheduling](https://slurm.schedmd.com/gres.html)
  - [High Throughput Computing Guide](https://slurm.schedmd.com/high_throughput.html)
  - [Preemption](https://slurm.schedmd.com/preempt.html)
  - [Quality of Service (QOS)](https://slurm.schedmd.com/qos.html)
  - [Resource Limits](https://slurm.schedmd.com/resource_limits.html)
  - [Resource Reservation Guide](https://slurm.schedmd.com/reservations.html)
  - [Sharing Consumable Resources](https://slurm.schedmd.com/cons_tres_share.html)
  - [Topology](https://slurm.schedmd.com/topology.html)
  - [Trackable Resources (TRES)](https://slurm.schedmd.com/tres.html)
- Cloud
  - [Cloud Scheduling Guide](https://slurm.schedmd.com/power_save.html)
  - [Slurm on Google Cloud Platform](https://github.com/schedmd/slurm-gcp)
  - [Deploying Slurm on AWS Parallel Computing Service](https://aws.amazon.com/pcs/)
  - [Slurm on Microsoft Azure and CycleCloud](https://github.com/Azure/cyclecloud-slurm)

## Slurm Developers

- [Contributor Guide](https://slurm.schedmd.com/contributor.html)
- [Programmer Guide](https://slurm.schedmd.com/programmer_guide.html)
- [Application Programmer Interface (API) Guide](https://slurm.schedmd.com/api.html)
- [Adding Files or Plugins to Slurm](https://slurm.schedmd.com/add.html)
- Design Information
  - [Generic Resource (GRES) Design Guide](https://slurm.schedmd.com/gres_design.html)
  - [Job Launch Design Guide](https://slurm.schedmd.com/job_launch.html)
  - [Select Plugin Design Guide](https://slurm.schedmd.com/select_design.html)
- [Plugin Programmer Guide](https://slurm.schedmd.com/plugins.html)
- Plugin Interface Details
  - [Command Line Filter Plugin Programmer Guide](https://slurm.schedmd.com/cli_filter_plugins.html)
  - [Job Submission Plugin Programmer Guide](https://slurm.schedmd.com/job_submit_plugins.html)
  - [PrEp Plugin Programmer Guide](https://slurm.schedmd.com/prep_plugins.html)
  - [Site Factor (Priority) Plugin Programmer Guide](https://slurm.schedmd.com/site_factor.html)