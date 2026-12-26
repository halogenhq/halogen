<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use Dotenv\Dotenv;
use Halogen\Console\McpToolCommand;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Env;
use Illuminate\Support\Facades\Process;
use Illuminate\Support\Str;

use function Illuminate\Support\artisan_binary;
use function Illuminate\Support\php_binary;

/**
 * A tool in a process of its own, as Laravel Boost runs its tools, since PHP can't load a changed class again.
 *
 * @internal
 */
final readonly class FreshProcess
{
    private const int SECONDS = 180;

    public function __construct(private Application $app) {}

    /**
     * @param  class-string<PanelTool>  $tool
     * @param  array<string, string>  $arguments
     * @return array<string, mixed>
     *
     * @throws Refusal
     */
    public function answer(string $tool, array $arguments): array
    {
        $output = Process::path($this->app->basePath())
            ->env($this->unset())
            ->timeout(self::SECONDS)
            ->run([php_binary(), artisan_binary(), McpToolCommand::NAME, $tool, json_encode((object) $arguments, JSON_THROW_ON_ERROR)])
            ->throw()
            ->output();
        // The application may print as it starts.
        /** @var string|object $answer */
        $answer = json_decode(Str::afterLast(rtrim($output), "\n"), flags: JSON_THROW_ON_ERROR);

        if (is_string($answer)) {
            throw new Refusal($answer);
        }

        /** @var array<string, mixed> */
        return (array) $answer;
    }

    /**
     * What this process has from `.env`, which the new one reads as it is by then.
     *
     * @return array<string, false>
     */
    private function unset(): array
    {
        $loaded = Dotenv::create(Env::getRepository(), $this->app->environmentPath(), $this->app->environmentFile())->safeLoad();

        return array_fill_keys(array_keys($loaded), false);
    }
}
