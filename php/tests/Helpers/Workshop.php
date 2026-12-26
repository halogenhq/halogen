<?php

declare(strict_types=1);

use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\InvalidDeclarations;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Workshop\Mechanic;
use Halogen\Tests\Fixtures\Workshop\MechanicResource;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\RepairResource;

use function Pest\Laravel\get;

function mechanic(string $name): Mechanic
{
    return Mechanic::query()->create(['name' => $name]);
}

/** @param array<string, mixed> $attributes */
function repair(array $attributes = []): Repair
{
    return Repair::query()->create(['title' => 'Kettle', ...$attributes])->refresh();
}

/** @param Closure(Columns<Repair>): Table $table */
function repairs(Closure $table): void
{
    RepairResource::$table = $table;
}

/** @return array<string, mixed> */
function bench(string $query = ''): array
{
    return wire(propsOf(get("/workshop/repairs?{$query}"), 'ResourcesIndexProps'));
}

/**
 * What a start refuses of the resources.
 *
 * @param  list<\Halogen\Resource<*>>  $resources
 * @return list<string>
 */
function startProblems(array $resources): array
{
    try {
        app(Declarations::class)->checkWithSchema($resources);
    } catch (InvalidDeclarations $invalid) {
        return $invalid->problems;
    }

    return [];
}

/**
 * What a start refuses of the table.
 *
 * @param  Closure(Columns<Repair>): Table  $table
 * @return list<string>
 */
function tableProblems(Closure $table): array
{
    repairs($table);
    $of = RepairResource::class.'::table(): ';
    $problems = startProblems([new RepairResource, new MechanicResource]);

    return array_values(array_map(fn (string $problem): string => str_replace($of, '', $problem), array_filter($problems, fn (string $problem): bool => str_starts_with($problem, $of))));
}
