<?php

declare(strict_types=1);

// The front controller of the bench under PHP-FPM: public/index.php, with what each request cost in its headers.

use Illuminate\Contracts\Http\Kernel;
use Illuminate\Foundation\Application;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;

require __DIR__.'/../vendor/autoload.php';

$cpu = function (): float {
    $used = getrusage() ?: [];

    return ($used['ru_utime.tv_sec'] + $used['ru_stime.tv_sec']) * 1000 + ($used['ru_utime.tv_usec'] + $used['ru_stime.tv_usec']) / 1000;
};
$started = $cpu();

/** @var Application $app */
$app = require __DIR__.'/../bootstrap/app.php';
$request = Request::capture();
$app->instance('request', $request);
$kernel = $app->make(Kernel::class);
$kernel->bootstrap();
$booted = $cpu();

$queries = $calls = 0;
DB::listen(function () use (&$queries): void {
    $queries++;
});
Gate::before(function () use (&$calls): void {
    $calls++;
});
$response = $kernel->handle($request);
$response->headers->add([
    'X-Bench-Boot' => (string) round($booted - $started, 2),
    'X-Bench-Cpu' => (string) round($cpu() - $started, 2),
    'X-Bench-Queries' => (string) $queries,
    'X-Bench-Policy-Calls' => (string) $calls,
    'X-Bench-Memory' => (string) intdiv(memory_get_peak_usage(), 1024),
]);
$response->send();
$kernel->terminate($request, $response);
