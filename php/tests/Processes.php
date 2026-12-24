<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Closure;
use Illuminate\Support\Facades\DB;
use RuntimeException;

/** Runs code of a test in processes of their own, each with its own connection to the database. */
final class Processes
{
    /** Whether the engine takes writes of several connections, which an SQLite database in memory has none of. */
    public static function work(): bool
    {
        return function_exists('pcntl_fork') && DB::connection()->getDriverName() !== 'sqlite';
    }

    /**
     * @param  Closure(int, Closure(string): void, Closure(string, int=): void): (int|string)  $run  Takes the process's place, what marks a point as reached, and what waits until so many processes marked one.
     * @return list<int|string> What each process returned.
     */
    public static function run(int $count, Closure $run): array
    {
        $directory = sys_get_temp_dir().'/halogen-processes-'.bin2hex(random_bytes(6));
        mkdir($directory);
        // A child that closed the test's own connection would end its session on the server.
        DB::disconnect();
        $children = [];
        foreach (range(0, $count - 1) as $at) {
            $child = pcntl_fork();
            if ($child === 0) {
                $mark = fn (string $point): int|false => file_put_contents("{$directory}/{$point}.{$at}", '');
                $await = function (string $point, int $of = 1) use ($directory): void {
                    $until = microtime(true) + 20;
                    while (count(glob("{$directory}/{$point}.*") ?: []) < $of) {
                        microtime(true) < $until ?: throw new RuntimeException("Nothing reached [{$point}].");
                        usleep(2000);
                    }
                };
                try {
                    $result = $run($at, function (string $point) use ($mark): void {
                        $mark($point);
                    }, $await);
                } catch (\Throwable $failure) {
                    $result = $failure::class.': '.$failure->getMessage();
                }
                file_put_contents("{$directory}/result-{$at}", serialize($result));
                // Without the shutdown of the test that this one is a copy of.
                posix_kill(posix_getpid(), SIGKILL);
            }
            $children[] = $child;
        }
        array_map(fn (int $child): int => pcntl_waitpid($child, $status), $children);
        $results = [];
        foreach (range(0, $count - 1) as $at) {
            $result = unserialize((string) @file_get_contents("{$directory}/result-{$at}"), ['allowed_classes' => false]);
            $results[] = is_int($result) || is_string($result) ? $result : 'It ended without a result.';
        }
        array_map(unlink(...), glob("{$directory}/*") ?: []);
        rmdir($directory);

        return $results;
    }
}
