<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\Resource;
use Illuminate\Console\GeneratorCommand;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Str;
use PhpToken;
use ReflectionMethod;

use function Laravel\Prompts\suggest;

/**
 * Gives a model's resource the method that declares its export or its import.
 *
 * @internal
 */
abstract class TransferMakeCommand extends GeneratorCommand
{
    use NamesModel, NamesPanel, ReadsText, ResolvesStubs;

    public function handle(): ?bool
    {
        $model = $this->modelOf($this->textArgument('model'));
        if ($model === null) {
            return false;
        }
        $class = $this->inPanel(rtrim($this->rootNamespace(), '\\'), class_basename($model).'Resource');
        if (! is_a($class, Resource::class, true)) {
            $this->components->error("[{$class}] is no resource: create it with make:halogen-resource.");

            return false;
        }
        $method = $this->transfer();
        $path = $this->getPath($class);
        $source = $this->files->get($path);
        $declared = self::find($source, $method);
        if ($declared !== null && ! $this->option('force')) {
            $this->components->error("[{$class}::{$method}()] already exists.");

            return false;
        }
        /** @var \Halogen\Resource<Model> $resource */
        $resource = $this->laravel->make($class);
        $variable = (new ReflectionMethod($class, 'table'))->getParameters()[0]->getName();
        [$body, $imports] = $this->body($resource, $model, $variable);
        if ($body === null) {
            return false;
        }
        if ($declared !== null) {
            $source = rtrim(substr($source, 0, $declared[0])).substr($source, $declared[1]);
        }
        $end = strrpos($source, '}');
        $source = rtrim(substr($source, 0, (int) $end))."\n\n{$body}\n".substr($source, (int) $end);
        foreach ($imports as $import) {
            $source = self::import($source, $import);
        }
        $this->files->put($path, $this->sortImports($source));
        $this->components->info("[{$class}::{$method}()] created successfully.");
        $this->hint($model);

        return null;
    }

    /** @return 'export'|'import' */
    abstract protected function transfer(): string;

    /**
     * The method and what it uses, or null once it said why there is none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array{string|null, list<class-string>}
     */
    abstract protected function body(Resource $resource, Model $model, string $variable): array;

    protected function hint(Model $model): void
    {
        if ($this->panel()?->notifications->isStored !== true) {
            $this->components->warn('The bell tells the user once the queue is done: call databaseNotifications() on the panel.');
        }
        $policy = Gate::getPolicyFor($model);
        if (is_object($policy) && ! method_exists($policy, $this->transfer())) {
            $this->components->bulletList([Str::ucfirst($this->transfer()).' is open to those who may '.($this->transfer() === 'export' ? 'list the records' : 'create one').". Give the policy an {$this->transfer()}() to say otherwise."]);
        }
    }

    protected function getStub(): string
    {
        return $this->stubPath('resource');
    }

    /** @return array<string, callable(): string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['model' => fn (): string => suggest("Which model's resource?", $this->possibleModels(), required: true)];
    }

    /** @return array{int, int}|null Where the method starts, with what stands above it, and where it ends. */
    private static function find(string $source, string $method): ?array
    {
        $tokens = PhpToken::tokenize($source);
        $at = 0;
        while (! ($tokens[$at]->is(T_FUNCTION) && ($tokens[$at + 2] ?? null)?->is($method) === true)) {
            if (++$at === count($tokens)) {
                return null;
            }
        }
        $start = $at;
        while ($tokens[$start - 1]->is([T_WHITESPACE, T_DOC_COMMENT, T_COMMENT, T_PUBLIC, T_FINAL])) {
            $start--;
        }
        $depth = 0;
        foreach (array_slice($tokens, $at) as $token) {
            $depth += match (true) {
                $token->is(['{', T_CURLY_OPEN, T_DOLLAR_OPEN_CURLY_BRACES]) => 1,
                $token->is('}') => -1,
                default => 0,
            };
            if ($depth === 0 && $token->is('}')) {
                return [$tokens[$start]->pos, $token->pos + 1];
            }
        }

        return null;
    }

    /** @param class-string $class */
    private static function import(string $source, string $class): string
    {
        return str_contains($source, "use {$class};") ? $source : (string) preg_replace('/^use /m', "use {$class};\nuse ", $source, 1);
    }
}
