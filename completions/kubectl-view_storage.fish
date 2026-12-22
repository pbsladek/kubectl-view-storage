complete -c kubectl-view_storage -s n -l namespace -d 'Show storage in this namespace' -r
complete -c kubectl-view_storage -l context -d 'Use this kubeconfig context' -r
complete -c kubectl-view_storage -l kubeconfig -d 'Read cluster configuration from this file' -r -F
complete -c kubectl-view_storage -l view -d 'Choose a storage inventory, summary, issues, or statistics view' -r -f -a "tree\t'Show storage grouped in a hierarchy'
table\t'List individual claims or volumes'
summary\t'Show totals for each group'
issues\t'Show findings and their evidence'
stats\t'Show size distributions and storage statistics'"
complete -c kubectl-view_storage -s o -l output -d 'Choose the report format' -r -f -a "text\t''
json\t''
csv\t''"
complete -c kubectl-view_storage -l color -d 'Choose when to color terminal output' -r -f -a "auto\t''
always\t''
never\t''"
complete -c kubectl-view_storage -l kind -d 'List claims (pvc) or persistent volumes (pv)' -r -f -a "pvc\t''
pv\t''"
complete -c kubectl-view_storage -s l -l selector -d 'Filter inventory by Kubernetes label selector' -r
complete -c kubectl-view_storage -l pvc -d 'Filter by claim name' -r
complete -c kubectl-view_storage -l pv -d 'Filter by persistent volume name' -r
complete -c kubectl-view_storage -l storage-class -d 'Filter by storage class (use an empty string for classless volumes)' -r
complete -c kubectl-view_storage -l driver -d 'Filter by storage driver' -r
complete -c kubectl-view_storage -l node -d 'Filter by the node hosting a consumer' -r
complete -c kubectl-view_storage -l statefulset -d 'Select claims referenced by live pods controlled by this StatefulSet' -r
complete -c kubectl-view_storage -l workload -d 'Select live claims by verified controller, e.g. deployment/api or cronjob/backup' -r
complete -c kubectl-view_storage -l metrics-source -d 'Choose the source of usage measurements' -r -f -a "kubelet\t''
prometheus\t''"
complete -c kubectl-view_storage -l prometheus-url -d 'Explicit Prometheus base URL; Kubernetes credentials are never reused' -r
complete -c kubectl-view_storage -l prometheus-token-file -d 'Read the Prometheus bearer token from this file' -r -F
complete -c kubectl-view_storage -l prometheus-ca-file -d 'Trust this CA certificate for Prometheus' -r -F
complete -c kubectl-view_storage -l prometheus-cluster -d 'Exact cluster label selector, e.g. cluster=production' -r
complete -c kubectl-view_storage -l compare -d 'Earlier JSON report used to calculate observed growth and time to full' -r -F
complete -c kubectl-view_storage -l watch -d 'Refresh after each collection, e.g. --watch 30s. Use ms, s, m, or h' -r
complete -c kubectl-view_storage -l watch-count -d 'Stop after this many watch cycles (otherwise continue until interrupted)' -r
complete -c kubectl-view_storage -l max-metrics-age -d 'Treat samples older than this duration as stale' -r
complete -c kubectl-view_storage -l warn-used -d 'Warn when usage reaches this percentage' -r
complete -c kubectl-view_storage -l critical-used -d 'Report critical pressure when usage reaches this percentage' -r
complete -c kubectl-view_storage -l fail-on -d 'Exit 3 for findings at or above this severity, or 4 if the check is inconclusive' -r
complete -c kubectl-view_storage -l timeout -d 'Limit collection time, e.g. --timeout 2m. Use ms, s, m, or h' -r
complete -c kubectl-view_storage -l request-timeout -d 'Limit the duration of each API request' -r
complete -c kubectl-view_storage -l concurrency -d 'Limit the number of simultaneous requests' -r
complete -c kubectl-view_storage -l completions -d 'Print shell completions without reading kubeconfig or contacting a cluster' -r -f -a "bash\t''
zsh\t''
fish\t''"
complete -c kubectl-view_storage -s g -l group-by -d 'Group from outermost to innermost, e.g. -g namespace,storageclass' -r -f -a "storageclass\t''
namespace\t''
pvc\t''
pv\t''
driver\t''
pod\t''
node\t''
accessmode\t''
volumemode\t''
phase\t''
statefulset\t''
workload\t''"
complete -c kubectl-view_storage -l units -d 'Units for text views and stats CSV: auto, B, KB..PB, or KiB..PiB (case insensitive)' -r -f -a "auto\t''
B\t''
KB\t''
MB\t''
GB\t''
TB\t''
PB\t''
KiB\t''
MiB\t''
GiB\t''
TiB\t''
PiB\t''"
complete -c kubectl-view_storage -l sort -d 'Sort records by field and direction, for example name:asc' -r -f -a "name\t''
requested\t''
provisioned\t''
used\t''
available\t''
used-percent\t''
inode-percent\t''
severity\t''
name:asc\t''
name:desc\t''
requested:asc\t''
requested:desc\t''
provisioned:asc\t''
provisioned:desc\t''
used:asc\t''
used:desc\t''
available:asc\t''
available:desc\t''
used-percent:asc\t''
used-percent:desc\t''
inode-percent:asc\t''
inode-percent:desc\t''
severity:asc\t''
severity:desc\t''"
complete -c kubectl-view_storage -s A -l all-namespaces -d 'Show storage across all namespaces'
complete -c kubectl-view_storage -s u -l utilization -d 'Show filesystem usage and sample freshness'
complete -c kubectl-view_storage -l wide -d 'Include volume details, declared consumers, and collection costs'
complete -c kubectl-view_storage -l prometheus-single-cluster -d 'Assert that the endpoint contains only the selected Kubernetes cluster'
complete -c kubectl-view_storage -l require-metrics -d 'Require complete, fresh byte metrics for eligible volumes. Exit 4 if inconclusive'
complete -c kubectl-view_storage -l build-info -d 'Print package version, build revision, compiler, and report schema, then exit'
complete -c kubectl-view_storage -s h -l help -d 'Print help (see more with \'--help\')'
complete -c kubectl-view_storage -s V -l version -d 'Print version'
