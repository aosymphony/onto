//! # onto-registry — the ontology facade
//!
//! Depends on EVERY `ontos-*` crate so their `register_ontos!` submissions
//! are pulled into the link graph; [`onto_core::all`] then returns the whole
//! ontology. The dependency list + the extern-crate block below are generated
//! (Phase 4) — keep them in sync with the `ontos/` tree.

#![allow(clippy::all)]

// Force-link every ontos crate (their registrations self-submit via inventory).
extern crate ontos_bpms_activiti as _;
extern crate ontos_bpms_bizagi as _;
extern crate ontos_bpms_bonita as _;
extern crate ontos_bpms_camunda as _;
extern crate ontos_bpms_flowable as _;
extern crate ontos_bpms_ibm_baw as _;
extern crate ontos_bpms_jbpm as _;
extern crate ontos_bpms_oracle_bpm as _;
extern crate ontos_bpms_pega as _;
extern crate ontos_bpms_sap_bpa as _;
extern crate ontos_bpms_tibco_bpm as _;
extern crate ontos_cache_aws_elasticache as _;
extern crate ontos_cache_aws_memorydb as _;
extern crate ontos_cache_azure_cache_for_redis as _;
extern crate ontos_cache_dragonfly as _;
extern crate ontos_cache_gcp_memorystore as _;
extern crate ontos_cache_hazelcast as _;
extern crate ontos_cache_keydb as _;
extern crate ontos_cache_memcached as _;
extern crate ontos_cache_redis as _;
extern crate ontos_cloud_alibaba_cloud as _;
extern crate ontos_cloud_aws as _;
extern crate ontos_cloud_azure as _;
extern crate ontos_cloud_digitalocean as _;
extern crate ontos_cloud_gcp as _;
extern crate ontos_cloud_ibm_cloud as _;
extern crate ontos_cloud_linode as _;
extern crate ontos_cloud_oci as _;
extern crate ontos_cm_ansible as _;
extern crate ontos_cm_orcharhino as _;
extern crate ontos_cm_satellite as _;
extern crate ontos_cm_galaxy as _;
extern crate ontos_cm_foreman as _;
extern crate ontos_cm_chef as _;
extern crate ontos_cm_puppet as _;
extern crate ontos_cm_salt as _;
extern crate ontos_db_ase as _;
extern crate ontos_db_cassandra as _;
extern crate ontos_db_db2_zos as _;
extern crate ontos_db_db2 as _;
extern crate ontos_db_edb_epas_biganimal as _;
extern crate ontos_db_edb_epas as _;
extern crate ontos_db_greenplum as _;
extern crate ontos_db_informix as _;
extern crate ontos_db_mariadb_galera as _;
extern crate ontos_db_mariadb as _;
extern crate ontos_db_maxdb as _;
extern crate ontos_db_mongodb_atlas as _;
extern crate ontos_db_mongodb as _;
extern crate ontos_db_mssql_azure as _;
extern crate ontos_db_mssql_managed_instance as _;
extern crate ontos_db_mssql_rds as _;
extern crate ontos_db_mssql as _;
extern crate ontos_db_mysql_aurora as _;
extern crate ontos_db_mysql_azureflex as _;
extern crate ontos_db_mysql_cloudsql as _;
extern crate ontos_db_mysql_rds as _;
extern crate ontos_db_mysql as _;
extern crate ontos_db_ora_adb as _;
extern crate ontos_db_ora_exa as _;
extern crate ontos_db_ora_oda as _;
extern crate ontos_db_ora as _;
extern crate ontos_db_pg_aurora as _;
extern crate ontos_db_pg_cloudsql as _;
extern crate ontos_db_pg_flexible as _;
extern crate ontos_db_pg_rds as _;
extern crate ontos_db_pg as _;
extern crate ontos_db_sap_hana as _;
extern crate ontos_fabric_cxl as _;
extern crate ontos_fabric_infiniband as _;
extern crate ontos_fabric_nvlink as _;
extern crate ontos_fabric_nvswitch as _;
extern crate ontos_fabric_omnipath as _;
extern crate ontos_fabric_roce as _;
extern crate ontos_fabric_slingshot as _;
extern crate ontos_fs_ddn_clt_lustre as _;
extern crate ontos_fs_ddn_srv_lustre as _;
extern crate ontos_fs_hpe_clt_lustre as _;
extern crate ontos_fs_hpe_srv_lustre as _;
extern crate ontos_fs_lnx_btrfs as _;
extern crate ontos_fs_lnx_clt_9p as _;
extern crate ontos_fs_lnx_clt_beegfs as _;
extern crate ontos_fs_lnx_clt_ceph_fuse as _;
extern crate ontos_fs_lnx_clt_ceph as _;
extern crate ontos_fs_lnx_clt_gpfs as _;
extern crate ontos_fs_lnx_clt_lustre as _;
extern crate ontos_fs_lnx_clt_nfs as _;
extern crate ontos_fs_lnx_clt_nss_ncp as _;
extern crate ontos_fs_lnx_clt_rclone_mount as _;
extern crate ontos_fs_lnx_clt_smb_kcifs as _;
extern crate ontos_fs_lnx_clt_smb_smbc as _;
extern crate ontos_fs_lnx_clt_sshfs as _;
extern crate ontos_fs_lnx_clt_vast as _;
extern crate ontos_fs_lnx_clt_vdura as _;
extern crate ontos_fs_lnx_clt_webdav as _;
extern crate ontos_fs_lnx_clt_wekafs as _;
extern crate ontos_fs_lnx_ext4 as _;
extern crate ontos_fs_lnx_f2fs as _;
extern crate ontos_fs_lnx_srv_9p as _;
extern crate ontos_fs_lnx_srv_beegfs as _;
extern crate ontos_fs_lnx_srv_ceph_nfs as _;
extern crate ontos_fs_lnx_srv_ceph_smb as _;
extern crate ontos_fs_lnx_srv_gpfs as _;
extern crate ontos_fs_lnx_srv_lustre as _;
extern crate ontos_fs_lnx_srv_nfs_ganesha as _;
extern crate ontos_fs_lnx_srv_nfs_kernel as _;
extern crate ontos_fs_lnx_srv_nss as _;
extern crate ontos_fs_lnx_srv_smb_ksmbd as _;
extern crate ontos_fs_lnx_srv_smb_samba as _;
extern crate ontos_fs_lnx_srv_vast_mp_nfs as _;
extern crate ontos_fs_lnx_srv_vast_mp_smb as _;
extern crate ontos_fs_lnx_srv_vdura_mp_directflow as _;
extern crate ontos_fs_lnx_srv_vdura_mp_nfs as _;
extern crate ontos_fs_lnx_srv_vdura_mp_smb as _;
extern crate ontos_fs_lnx_srv_webdav_apache_mod_dav as _;
extern crate ontos_fs_lnx_srv_webdav_lighttpd_dav as _;
extern crate ontos_fs_lnx_srv_webdav_nginx_dav as _;
extern crate ontos_fs_lnx_srv_wekafs_nfs as _;
extern crate ontos_fs_lnx_srv_wekafs_smb as _;
extern crate ontos_fs_lnx_srv_wekafs as _;
extern crate ontos_fs_lnx_tmpfs as _;
extern crate ontos_fs_lnx_vxcfs as _;
extern crate ontos_fs_lnx_vxfs as _;
extern crate ontos_fs_lnx_xfs as _;
extern crate ontos_fs_lnx_zfs as _;
extern crate ontos_fs_mac_apfs as _;
extern crate ontos_fs_mac_hfs_plus as _;
extern crate ontos_fs_sol_zfs as _;
extern crate ontos_fs_srv_onefs_mp_nfs as _;
extern crate ontos_fs_srv_onefs_mp_smb as _;
extern crate ontos_fs_srv_qumulo_mp_nfs as _;
extern crate ontos_fs_srv_qumulo_mp_smb as _;
extern crate ontos_fs_srv_weka_appliance_fs as _;
extern crate ontos_fs_srv_weka_appliance_nfs as _;
extern crate ontos_fs_srv_weka_appliance_smb as _;
extern crate ontos_fs_win_exfat as _;
extern crate ontos_fs_win_ntfs as _;
extern crate ontos_fs_win_refs as _;
extern crate ontos_iac_bicep as _;
extern crate ontos_iac_cloudformation as _;
extern crate ontos_iac_opentofu as _;
extern crate ontos_iac_pulumi as _;
extern crate ontos_iac_terraform as _;
extern crate ontos_idp_auth0 as _;
extern crate ontos_idp_aws_cognito as _;
extern crate ontos_idp_gcp_identity_platform as _;
extern crate ontos_idp_keycloak as _;
extern crate ontos_idp_microsoft_entra_id as _;
extern crate ontos_idp_okta as _;
extern crate ontos_idp_onelogin as _;
extern crate ontos_idp_ping_identity as _;
extern crate ontos_ipaas_make as _;
extern crate ontos_ipaas_n8n as _;
extern crate ontos_ipaas_opentext_ac as _;
extern crate ontos_ipaas_power_automate as _;
extern crate ontos_ipaas_servicenow_flow as _;
extern crate ontos_ipaas_zapier as _;
extern crate ontos_mftr_axway as _;
extern crate ontos_mftr_bmc as _;
extern crate ontos_mftr_cleo as _;
extern crate ontos_mftr_coviant as _;
extern crate ontos_mftr_globalscape as _;
extern crate ontos_mftr_ibm_sfg as _;
extern crate ontos_mftr_jscape as _;
extern crate ontos_mftr_solarwinds as _;
extern crate ontos_mftr_stonebranch as _;
extern crate ontos_msg_activemq as _;
extern crate ontos_msg_aws_eventbridge as _;
extern crate ontos_msg_aws_kinesis as _;
extern crate ontos_msg_aws_sns as _;
extern crate ontos_msg_aws_sqs as _;
extern crate ontos_msg_azure_event_grid as _;
extern crate ontos_msg_azure_event_hubs as _;
extern crate ontos_msg_azure_service_bus as _;
extern crate ontos_msg_gcp_pubsub as _;
extern crate ontos_msg_ibm_mq as _;
extern crate ontos_msg_kafka as _;
extern crate ontos_msg_nats as _;
extern crate ontos_msg_pulsar as _;
extern crate ontos_msg_rabbitmq as _;
extern crate ontos_net_arista as _;
extern crate ontos_net_cisco as _;
extern crate ontos_net_cumulus as _;
extern crate ontos_net_f5 as _;
extern crate ontos_net_fortinet as _;
extern crate ontos_net_juniper as _;
extern crate ontos_net_palo_alto as _;
extern crate ontos_net_sonicwall as _;
extern crate ontos_objstor_azure_blob as _;
extern crate ontos_objstor_gcp_cloud_storage as _;
extern crate ontos_objstor_lnx_srv_ceph_rgw as _;
extern crate ontos_objstor_lnx_srv_vast_mp_s3 as _;
extern crate ontos_objstor_lnx_srv_vdura_mp_s3 as _;
extern crate ontos_objstor_lnx_srv_wekafs_s3 as _;
extern crate ontos_objstor_s3 as _;
extern crate ontos_objstor_srv_hcp_appliance as _;
extern crate ontos_objstor_srv_hcp_cloud as _;
extern crate ontos_objstor_srv_hcp_ucp as _;
extern crate ontos_objstor_srv_hcp_vm as _;
extern crate ontos_objstor_srv_onefs_mp_s3 as _;
extern crate ontos_objstor_srv_qumulo_mp_s3 as _;
extern crate ontos_objstor_srv_weka_s3 as _;
extern crate ontos_obsv_datadog as _;
extern crate ontos_obsv_grafana as _;
extern crate ontos_obsv_kibana as _;
extern crate ontos_obsv_perses as _;
extern crate ontos_obsv_splunk as _;
extern crate ontos_orc_aks as _;
extern crate ontos_orc_eks as _;
extern crate ontos_orc_gke as _;
extern crate ontos_orc_k3s as _;
extern crate ontos_orc_kubernetes as _;
extern crate ontos_orc_nomad as _;
extern crate ontos_orc_oke as _;
extern crate ontos_orc_openshift as _;
extern crate ontos_orc_rancher as _;
extern crate ontos_prot_acronis as _;
extern crate ontos_prot_arcserve as _;
extern crate ontos_prot_avamar_appliance as _;
extern crate ontos_prot_avamar as _;
extern crate ontos_prot_cohesity_appliance as _;
extern crate ontos_prot_cohesity as _;
extern crate ontos_prot_commvault_appliance as _;
extern crate ontos_prot_commvault as _;
extern crate ontos_prot_datto_appliance as _;
extern crate ontos_prot_datto as _;
extern crate ontos_prot_networker as _;
extern crate ontos_prot_rubrik_appliance as _;
extern crate ontos_prot_rubrik as _;
extern crate ontos_prot_spectrum_protect as _;
extern crate ontos_prot_veeam as _;
extern crate ontos_prot_veritas_netbackup_appliance as _;
extern crate ontos_prot_veritas_netbackup as _;
extern crate ontos_rpa_automation_anywhere as _;
extern crate ontos_rpa_blue_prism as _;
extern crate ontos_rpa_ibm_rpa as _;
extern crate ontos_rpa_nice_apa as _;
extern crate ontos_rpa_pega_rpa as _;
extern crate ontos_rpa_power_automate_desktop as _;
extern crate ontos_rpa_tungsten as _;
extern crate ontos_rpa_uipath as _;
extern crate ontos_rpa_workfusion as _;
extern crate ontos_saas_confluence as _;
extern crate ontos_saas_google_workspace as _;
extern crate ontos_saas_jira as _;
extern crate ontos_saas_m365 as _;
extern crate ontos_saas_salesforce as _;
extern crate ontos_saas_slack as _;
extern crate ontos_stor_sys_brocade_san as _;
extern crate ontos_stor_sys_cisco_mds as _;
extern crate ontos_stor_sys_ceph as _;
extern crate ontos_stor_sys_ddn_lustre as _;
extern crate ontos_stor_sys_dell_centera as _;
extern crate ontos_stor_sys_dell_powerscale as _;
extern crate ontos_stor_sys_fujitsu_eternus as _;
extern crate ontos_stor_sys_hitachi_hnas as _;
extern crate ontos_stor_sys_hpe_clusterstor as _;
extern crate ontos_stor_sys_huawei_oceanstor_dorado as _;
extern crate ontos_stor_sys_huawei_oceanstor_pacific as _;
extern crate ontos_stor_sys_ibm_storage_scale as _;
extern crate ontos_stor_sys_netapp_ontap as _;
extern crate ontos_stor_sys_pure_flasharray as _;
extern crate ontos_stor_sys_pure_flashblade as _;
extern crate ontos_stor_sys_qumulo as _;
extern crate ontos_stor_sys_vast as _;
extern crate ontos_stor_sys_vdura as _;
extern crate ontos_stor_sys_weka as _;
extern crate ontos_ctr_docker as _;
extern crate ontos_ctr_podman as _;
extern crate ontos_ipaas_azure_logic_apps as _;
extern crate ontos_virt_harvester as _;
extern crate ontos_virt_hyperv as _;
extern crate ontos_virt_kubevirt as _;
extern crate ontos_virt_libvirt as _;
extern crate ontos_virt_nutanix as _;
extern crate ontos_virt_openshift_virt as _;
extern crate ontos_virt_opennebula as _;
extern crate ontos_virt_proxmox as _;
extern crate ontos_virt_vsphere as _;
extern crate ontos_wf_cicd_azure_devops as _;
extern crate ontos_wf_cicd_github_actions as _;
extern crate ontos_wf_cicd_gitlab as _;
extern crate ontos_wf_cicd_jenkins as _;
extern crate ontos_wf_dag_airflow as _;
extern crate ontos_wf_dag_argo_workflows as _;
extern crate ontos_wf_dag_astro as _;
extern crate ontos_wf_dag_aws_mwaa as _;
extern crate ontos_wf_dag_aws_step_functions as _;
extern crate ontos_wf_dag_azure_data_factory as _;
extern crate ontos_wf_dag_dagster as _;
extern crate ontos_wf_dag_dolphinscheduler as _;
extern crate ontos_wf_dag_gcp_cloud_composer as _;
extern crate ontos_wf_dag_kestra as _;
extern crate ontos_wf_dag_prefect as _;
extern crate ontos_wf_dag_temporal as _;
extern crate ontos_wf_itom_opentext_oo as _;
extern crate ontos_wf_itom_opentext_dca as _;
extern crate ontos_wf_itom_opentext_sa as _;
extern crate ontos_wf_job_activebatch as _;
extern crate ontos_wf_job_anow as _;
extern crate ontos_wf_job_automic as _;
extern crate ontos_wf_job_autosys as _;
extern crate ontos_wf_job_batchman as _;
extern crate ontos_wf_job_ca_wla as _;
extern crate ontos_wf_job_controlm as _;
extern crate ontos_wf_job_flux as _;
extern crate ontos_wf_job_hcl as _;
extern crate ontos_wf_job_iwa as _;
extern crate ontos_wf_job_redwood as _;
extern crate ontos_wf_job_stonebranch as _;
extern crate ontos_wf_job_tidal as _;
extern crate ontos_wl_altair_grid_engine as _;
extern crate ontos_wl_aws_batch as _;
extern crate ontos_wl_htcondor as _;
extern crate ontos_wl_lsf as _;
extern crate ontos_wl_moab as _;
extern crate ontos_wl_openpbs as _;
extern crate ontos_wl_pbs_pro as _;
extern crate ontos_wl_slurm as _;

pub use onto_core::{all, by_action, by_capability, get, OntosType};

#[cfg(test)]
mod tests {
    use asif_entity::{KnownAction, KnownCapability};

    #[test]
    fn whole_ontology_is_collected() {
        let n = onto_core::all().count();
        assert!(n >= 300, "expected the full ontos set, collected {n}");
    }

    #[test]
    fn representative_slice_present() {
        let ids: Vec<_> = onto_core::all().map(|o| o.id).collect();
        for want in ["ontos-db-pg","ontos-stor-netapp-ontap","ontos-wl-slurm","ontos-stor-ibm-storage-scale"] {
            assert!(ids.contains(&want), "missing {want}");
        }
    }

    #[test]
    fn storage_snapdiff_refinement_is_file_only() {
        let g = |id| onto_core::get(id).unwrap_or_else(|| panic!("missing {id}"));
        // File NAS with real changed-file APIs → SnapDiff present.
        for id in ["ontos-stor-netapp-ontap", "ontos-stor-qumulo", "ontos-stor-dell-powerscale"] {
            assert!(g(id).actions.contains(&KnownAction::SnapDiff), "{id} should snapdiff");
        }
        // CAS archive (immutable) → no Snapshot, no SnapDiff.
        let centera = g("ontos-stor-dell-centera");
        assert!(!centera.actions.contains(&KnownAction::SnapDiff));
        assert!(!centera.actions.contains(&KnownAction::Snapshot));
        // Block-only array → Snapshot yes, SnapDiff no (changed-block, not changed-file).
        let fa = g("ontos-stor-pure-flasharray");
        assert!(fa.actions.contains(&KnownAction::Snapshot));
        assert!(!fa.actions.contains(&KnownAction::SnapDiff));
        // Every storage system is still Protectable.
        for s in onto_core::all().filter(|o| o.category == "stor") {
            assert!(s.capabilities.contains(&KnownCapability::Protectable));
        }
    }

    #[test]
    fn every_declared_action_has_its_capability() {
        for o in onto_core::all() {
            for a in o.actions {
                assert!(o.capabilities.contains(&a.required_capability()),
                    "{}: action {:?} missing gate {:?}", o.id, a, a.required_capability());
            }
        }
    }
}
