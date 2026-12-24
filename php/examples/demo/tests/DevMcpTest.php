<?php

declare(strict_types=1);

use App\Models\User;
use Halogen\DevMcp\Definition;
use Halogen\DevMcp\DevServer;
use Halogen\Testing\CaseMatcher;
use Halogen\Testing\ContractValidator;
use Illuminate\Support\Facades\File;
use Laravel\Mcp\Server\Transport\FakeTransporter;
use Tests\TestCase;

/** @return array{answer?: mixed, error?: mixed} */
function callDevServer(string $tool, stdClass $arguments): array
{
    $transport = new class extends FakeTransporter
    {
        public string $sent = '';

        public function send(string $message, ?string $sessionId = null): void
        {
            $this->sent = $message;
        }
    };
    $server = app()->make(DevServer::class, ['transport' => $transport]);
    $server->start();
    $server->handle((string) json_encode(['jsonrpc' => '2.0', 'id' => 1, 'method' => 'tools/call', 'params' => ['name' => $tool, 'arguments' => $arguments]]));
    $sent = json_decode($transport->sent, flags: JSON_THROW_ON_ERROR);

    return data_get($sent, 'result.isError') === false
        ? ['answer' => data_get($sent, 'result.structuredContent')]
        : ['error' => data_get($sent, 'result.content.0.text')];
}

/** @return array<string, array{stdClass}> */
function devServerCases(): array
{
    /** @var object{cases: list<stdClass&object{description: string}>} $file */
    $file = json_decode((string) file_get_contents(__DIR__.'/../../../../conformance/dev-mcp/cases.json'), flags: JSON_THROW_ON_ERROR);

    return array_column(array_map(fn (stdClass $case): array => [$case->description, [$case]], $file->cases), 1, 0);
}

/** @return list<object{case: string, phase: string, replace?: stdClass}> */
function missingFromDevServer(): array
{
    /** @var object{missing: list<object{case: string, phase: string, replace?: stdClass}>} $file */
    $file = json_decode((string) file_get_contents(__DIR__.'/dev-mcp-known-missing.json'), flags: JSON_THROW_ON_ERROR);

    return $file->missing;
}

it('answers each call of the development server as every language does', function (stdClass $case) {
    /** @var stdClass&object{description: string, tool: string, persona?: string, arguments: stdClass, answer?: stdClass, error?: string, php?: object{replace: stdClass, note: string}} $case */
    if ($case->tool === 'search-docs' || $case->tool === 'read-doc') {
        $copy = base_path('../../resources/dev-mcp/docs.json');
        if (! File::exists($copy)) {
            TestCase::markTestSkipped('CI writes the copy of the docs: run `npm run copies`.');
        }
    }
    $arguments = clone $case->arguments;
    if (isset($case->persona)) {
        $arguments->as = (string) User::query()->where('role', $case->persona)->oldest('id')->firstOrFail()->id;
    }
    $missing = array_find(missingFromDevServer(), fn (object $missing): bool => str_starts_with($case->description, $missing->case));
    foreach ([...(array) data_get($case, 'php.replace', []), ...(array) ($missing->replace ?? [])] as $pointer => $value) {
        CaseMatcher::replace($case, (string) $pointer, $value);
    }

    $actual = callDevServer($case->tool, $arguments);
    $problems = (new CaseMatcher)->problems(isset($case->answer) ? (object) ['answer' => $case->answer] : (object) ['error' => $case->error ?? ''], (object) $actual, 'result');
    if (isset($actual['answer']) && $problems === []) {
        $path = (string) tempnam(sys_get_temp_dir(), 'output-schema');
        File::put($path, (string) json_encode(app(Definition::class)->tool($case->tool)->outputSchema));
        $problems = ContractValidator::describes($path, $actual['answer'], $case->tool);
        File::delete($path);
        $schema = data_get($actual, 'answer.schema');
        if ($schema !== null) {
            $problems = [...$problems, ...ContractValidator::problems('schema.schema.json#/$defs/Resource', $schema, 'schema')];
        }
    }

    $missing !== null && ! isset($missing->replace) ? expect($problems)->not->toBe([]) : expect($problems)->toBe([]);
})->with(devServerCases());

it('keeps each entry of what the development server lacks on a case', function () {
    $cases = array_keys(devServerCases());

    expect(array_filter(array_column(missingFromDevServer(), 'case'), fn (string $missing): bool => ! array_any($cases, fn (string $case): bool => str_starts_with($case, $missing))))->toBe([]);
});
