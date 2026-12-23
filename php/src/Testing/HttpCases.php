<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Request;
use InvalidArgumentException;
use Opis\JsonSchema\CompliantValidator;
use Opis\JsonSchema\Errors\ErrorFormatter;
use PHPUnit\Framework\Assert;
use RecursiveDirectoryIterator;
use RecursiveIteratorIterator;
use SplFileInfo;
use stdClass;
use Symfony\Component\HttpFoundation\Response;

/**
 * The cases of `conformance/http`, which every implementation of Halogen answers the same.
 *
 *     $cases = HttpCases::read(base_path('../../../conformance/http'));
 *
 *     it('answers as every implementation does', function (string $name) use ($cases) {
 *         $cases->run($name, app(), fn (string $role) => User::query()->where('role', $role)->oldest('id')->firstOrFail());
 *     })->with($cases->names());
 */
final readonly class HttpCases
{
    /**
     * @param  array<string, stdClass>  $cases
     * @param  array<string, string>  $missing
     */
    private function __construct(private array $cases, private array $missing = []) {}

    /** Reads each case under the directory, which its `case.schema.json` checks. */
    public static function read(string $directory): self
    {
        $validator = new CompliantValidator;
        $format = json_decode((string) file_get_contents("{$directory}/case.schema.json"), flags: JSON_THROW_ON_ERROR);
        assert($format instanceof stdClass);
        $cases = [];
        /** @var SplFileInfo $file */
        foreach (new RecursiveIteratorIterator(new RecursiveDirectoryIterator($directory, RecursiveDirectoryIterator::SKIP_DOTS)) as $file) {
            if ($file->getExtension() !== 'json' || $file->getBasename() === 'case.schema.json' || $file->getBasename() === 'known-missing.json') {
                continue;
            }
            $name = substr($file->getPathname(), strlen($directory) + 1, -strlen('.json'));
            $case = json_decode((string) file_get_contents($file->getPathname()), flags: JSON_THROW_ON_ERROR);
            $error = $validator->validate($case, $format)->error();
            if ($error !== null || ! $case instanceof stdClass) {
                throw new InvalidArgumentException("The case {$name} isn't what case.schema.json describes: ".json_encode($error === null ? null : (new ErrorFormatter)->format($error)));
            }
            $cases[$name] = $case;
        }
        ksort($cases);

        return new self($cases);
    }

    /** The cases of an area, such as `authentication`. */
    public function only(string ...$areas): self
    {
        return new self(array_filter($this->cases, fn (string $name): bool => in_array(dirname($name), $areas, true), ARRAY_FILTER_USE_KEY), $this->missing);
    }

    public function except(string ...$areas): self
    {
        return new self(array_filter($this->cases, fn (string $name): bool => ! in_array(dirname($name), $areas, true), ARRAY_FILTER_USE_KEY), $this->missing);
    }

    /** Takes a file that lists `{case, phase}` under `missing`: the cases that the backend doesn't pass yet. */
    public function knownMissing(string $path): self
    {
        $file = json_decode((string) file_get_contents($path), flags: JSON_THROW_ON_ERROR);
        $missing = [];
        foreach (is_object($file) ? (array) ($file->missing ?? []) : [] as $entry) {
            $name = is_object($entry) && is_string($entry->case ?? null) ? $entry->case : '';
            $phase = is_object($entry) && is_string($entry->phase ?? null) ? $entry->phase : '';
            if (! isset($this->cases[$name]) || $phase === '' || isset($missing[$name])) {
                throw new InvalidArgumentException("{$path} lists [{$name}], which isn't a case, is there twice or has no phase.");
            }
            $missing[$name] = $phase;
        }

        return new self($this->cases, $missing);
    }

    /** @return list<string> */
    public function names(): array
    {
        return array_keys($this->cases);
    }

    /**
     * The environment that the case starts the application with.
     *
     * @return array<string, string>
     */
    public function env(string $name): array
    {
        /** @var array<string, string> */
        return (array) ($this->get($name)->env ?? []);
    }

    /**
     * Sends the case's requests in turn, and fails at the first answer that differs.
     *
     * @param  callable(string): Authenticatable  $persona  The user who first took a role.
     * @param  (Closure(Request, (Closure(): void)|null): Response)|null  $serve  What answers a request in place of the kernel, such as a worker of Octane's. The closure it gets logs the persona in.
     */
    public function run(string $name, Application $app, callable $persona, ?string $guard = null, ?Closure $serve = null): void
    {
        $problem = (new HttpCase($name, $this->get($name), $app, $persona(...), $guard, $serve))->problem();
        $phase = $this->missing[$name] ?? null;
        if ($phase !== null) {
            Assert::assertNotNull($problem, "{$name} passes: take it off the known missing cases, which list it for {$phase}.");
            Assert::markTestSkipped("Passes from {$phase}.");
        }
        Assert::assertNull($problem, (string) $problem);
    }

    private function get(string $name): stdClass
    {
        return $this->cases[$name] ?? throw new InvalidArgumentException("There is no case {$name}.");
    }
}
