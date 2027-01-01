<?php

// What OPcache holds in the server that answers, which the run records once for each of PHP's.
$status = opcache_get_status(false) ?: [];
echo json_encode([
    'sapi' => PHP_SAPI, 'enabled' => $status['opcache_enabled'] ?? false, 'scripts' => $status['opcache_statistics']['num_cached_scripts'] ?? 0,
    'misses' => $status['opcache_statistics']['misses'] ?? null, 'hits' => $status['opcache_statistics']['hits'] ?? null,
    'used_mb' => round(($status['memory_usage']['used_memory'] ?? 0) / 1048576, 1), 'jit' => $status['jit']['on'] ?? false,
    'jit_buffer_used_mb' => round((($status['jit']['buffer_size'] ?? 0) - ($status['jit']['buffer_free'] ?? 0)) / 1048576, 1),
    'validate_timestamps' => ini_get('opcache.validate_timestamps'), 'memory_limit' => ini_get('memory_limit'), 'xdebug' => extension_loaded('xdebug'),
]);
