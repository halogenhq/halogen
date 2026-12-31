<?php

declare(strict_types=1);

namespace Halogen\Api;

use Composer\InstalledVersions;
use Halogen\Action\ActionKind;
use Halogen\Ai\ProgramOperation;
use Halogen\Ai\Server;
use Halogen\Ai\ServerAddress;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\JsonSchemas;
use Halogen\Records\ProgramActions;
use Halogen\Records\ProgramFiles;
use Halogen\Records\ProgramRelations;
use Halogen\Schema\Operation;
use Halogen\Tenancy\Subscription;
use Illuminate\Contracts\Foundation\Application;
use RuntimeException;

/**
 * The API as an OpenAPI 3.1 document. It is one for every user, in English.
 *
 * @internal
 *
 * @phpstan-type Json array<string, mixed>
 */
final readonly class OpenApi
{
    private const array CONTRACT = [
        'api' => ['AcceptedRun', 'ActionRunResult', 'PanelActionResult', 'RecordPage', 'RunState', 'RunStatus'],
        'pages' => ['GlobalSearchResult', 'GlobalSearchResultAction', 'GlobalSearchResultDetail', 'GlobalSearchResultGroup'],
        'errors' => ['Problem', 'ProblemError'],
        'paginator' => ['PaginatorLink'],
        'records' => ['ColumnSummaries', 'Outcome', 'RecordGroup', 'RecordOutcome', 'TableSummaries'],
        'schema' => ['Color'],
    ];

    private const string IF_MATCH_WRITE = 'The `ETag` of the version that the client read: without it the write is a `428`, and with an older one a `412` that carries the record as it is now.';

    private const string IF_MATCH_RUN = 'For an action that requires the records\' versions, the `ETag` of each selected record: without it the run is a `428`, and an action of one record with an older one a `412` that carries the record as it is now.';

    public function __construct(private Application $app, private PanelDefinition $panel, private PanelResources $resources, private ProgramActions $actions, private ProgramRelations $relations) {}

    /** @return Json */
    public function document(): array
    {
        $locale = $this->app->getLocale();
        $this->app->setLocale('en');
        try {
            return $this->describe();
        } finally {
            $this->app->setLocale($locale);
        }
    }

    /** @return Json */
    private function describe(): array
    {
        $paths = $tags = [];
        $schemas = self::contract();
        $hasActions = false;
        foreach ($this->resources->programs(Server::Api) as $resource) {
            $at = new Exposed($resource, $resource->resolveApi(), address: "/{$resource->slug()}");
            $slug = $resource->slug();
            $tags[] = ['name' => $slug, ...($at->access->description === null ? [] : ['description' => $at->access->description])];
            $schemas["{$slug}.row"] = JsonSchemas::row($at);
            $schemas["{$slug}.record"] = JsonSchemas::record($at);
            $paths = [...$paths, ...$this->ofResource($at)];
            $hasActions = $hasActions || $at->access->opens(ProgramOperation::Run);
        }
        if ($this->panel->programs->api->searches ?? false) {
            $paths['/search']['get'] = [
                'tags' => ['search'],
                'summary' => 'Search the records',
                'operationId' => 'search',
                'parameters' => [self::parameter('query', 'search', 'What to search for, cut to 1,000 characters.', ['type' => 'string'])],
                'responses' => self::responses([200 => self::json('The results by resource, as the panel\'s global search groups them.', ['type' => 'array', 'items' => self::ref('GlobalSearchResultGroup')])], [401, 429]),
            ];
        }
        foreach ($this->actions->openedOfPanel($this->panel->programs->actionsOf(Server::Api)) as $name => [$page]) {
            $paths["/actions/{$name}"]['post'] = self::gated(Subscription::isPaid($this->panel->tenancy, $page), [
                'tags' => ['actions'],
                'summary' => "Run `{$name}`",
                'operationId' => "actions.{$name}",
                'requestBody' => self::body(self::closed(['input' => ['type' => 'object', 'description' => 'The action\'s input, as its modal takes it.']])),
                'responses' => self::responses([200 => self::json('The action\'s data.', self::ref('PanelActionResult'))], [401, 403, 404, 406, 422, 423, 429]),
            ]);
        }
        if ($hasActions) {
            $paths['/runs/{id}']['get'] = [
                'tags' => ['runs'],
                'summary' => 'Read a queued run',
                'operationId' => 'runs.read',
                'parameters' => [self::parameter('path', 'id', 'The run\'s ID, from the `Location` of its `202`.')],
                'responses' => self::responses([200 => self::json('The run\'s status and, once it ended, its outcome on each record.', self::ref('RunStatus'))], [401, 404, 405, 429]),
            ];
        }
        $root = ServerAddress::url(ApiRoutes::path($this->panel), $this->panel->tenantHost());

        return [
            'openapi' => '3.1.0',
            'info' => ['title' => "{$this->panel->brand()} API", 'version' => InstalledVersions::getPrettyVersion('halogen/halogen') ?? 'dev'],
            'servers' => [$this->panel->tenant === null ? ['url' => $root] : [
                'url' => $root,
                'variables' => ['tenant' => ['default' => '', 'description' => 'The tenant\'s segment, as its URLs in the panel have it.']],
            ]],
            'security' => [['bearer' => []]],
            'tags' => $tags,
            'paths' => (object) $paths,
            'components' => [
                'schemas' => $schemas,
                'responses' => ['Problem' => [
                    'description' => 'The request failed, as RFC 9457\'s problem details say.',
                    'content' => ['application/problem+json' => ['schema' => self::ref('Problem')]],
                ]],
                'securitySchemes' => ['bearer' => [
                    'type' => 'http',
                    'scheme' => 'bearer',
                    'description' => 'A personal access token of one of the panel\'s users, whose scopes narrow what the user may do.',
                ]],
            ],
        ];
    }

    /** @return array<string, array<string, Json>> By path, then by method. */
    private function ofResource(Exposed $at): array
    {
        $slug = $at->resource->slug();
        $parent = $at->resource->parentResource();
        $base = $parent === null ? "/{$slug}" : "/{$parent->slug()}/{parent_key}/{$slug}";
        $record = "{$base}/{key}";
        $key = self::parameter('path', 'key', 'The record\'s key.');
        $read = self::ref("{$slug}.record");
        $isPaid = Subscription::isPaid($this->panel->tenancy, $at->resource);
        $verbs = [
            [ProgramOperation::ViewAny, $base, 'get', $this->list($at)],
            [ProgramOperation::Create, $base, 'post', $this->operation($at, 'create', "Create one of the {$slug}", [
                'requestBody' => self::body(JsonSchemas::input($at, Operation::Create)),
                'responses' => self::responses([201 => self::json('The record, whose URL is at `Location`. A token that doesn\'t read gets no body.', $read, $at->isVersioned())], [401, 403, 404, 409, 422, 429]),
            ])],
            [ProgramOperation::View, $record, 'get', $this->operation($at, 'read', "Read one of the {$slug}", [
                'parameters' => [$key, ...($at->isVersioned() ? [self::parameter('header', 'If-None-Match', 'The `ETag` of the version that the client holds, which answers `304` when it is still the record\'s.')] : [])],
                'responses' => self::responses([
                    200 => self::json('The record.', $read, $at->isVersioned()),
                    ...($at->isVersioned() ? [304 => ['description' => 'The record hasn\'t changed since the version that `If-None-Match` names.']] : []),
                ], [401, 403, 404, 429]),
            ])],
            [ProgramOperation::Update, $record, 'patch', $this->overVersion($at, self::IF_MATCH_WRITE, 'update', "Update one of the {$slug}", [$key], self::body(JsonSchemas::input($at, Operation::Edit)), [
                200 => self::json('The record, updated.', $read, $at->isVersioned()),
                204 => ['description' => 'The record is updated, and out of what the user or the credential may read.'],
            ], [401, 403, 404, 409, 422, 429])],
            [ProgramOperation::Delete, $record, 'delete', $this->overVersion($at, self::IF_MATCH_WRITE, 'delete', "Delete one of the {$slug}", [$key], null, [
                204 => ['description' => 'The record is deleted.'],
            ], [401, 403, 404, 409, 429])],
        ];
        $paths = [];
        foreach ($verbs as [$operation, $path, $method, $described]) {
            if ($at->access->opens($operation)) {
                $paths[$path][$method] = self::gated($isPaid, $described);
            }
        }
        $files = ProgramFiles::places($at);
        if ($files !== []) {
            $places = implode(', ', array_map(fn (string $place): string => "`{$place}`", $files));
            $paths["{$record}/".ApiRoutes::FILES.'/{file}']['get'] = self::gated($isPaid, $this->operation($at, 'files.read', "Download a file of one of the {$slug}", [
                'parameters' => [$key, self::parameter('path', 'file', "The field that holds the file: {$places}. A position from 0 follows a field that lists its files, as in `{field}.0`, and stands in place of `*`.")],
                'responses' => self::responses([200 => ['description' => 'The file\'s bytes, in the type that its disk gives it.', 'content' => ['*/*' => (object) []]]], [401, 403, 404, 429]),
            ]));
        }
        foreach ($this->actions->opened($at) as $name => $action) {
            $paths["{$base}/actions/{$name}"]['post'] = self::gated($isPaid, $this->overVersion($at, self::IF_MATCH_RUN, "actions.{$name}", "Run `{$name}`", [], self::body(self::closed([
                'selection' => $action->kind === ActionKind::Bulk ? self::selection() : [
                    ...self::closed(['keys' => [...self::keys(), 'maxItems' => 1]]),
                    'description' => 'The record to run on, or none for an action of the resource as a whole.',
                ],
                'input' => [...JsonSchemas::ofFields($action->fields), 'description' => 'The action\'s input, as its modal takes it.'],
            ], $action->kind === ActionKind::Bulk ? ['selection'] : [])), [
                200 => self::json('The outcome of each record, and the action\'s data.', self::ref('ActionRunResult')),
                202 => [
                    ...self::json('The run is queued: its status is at `Location`, which `run` repeats.', self::ref('AcceptedRun')),
                    'headers' => ['Location' => ['description' => 'The URL of the run, `{api}/runs/{id}`.', 'required' => true, 'schema' => ['type' => 'string']]],
                ],
            ], [401, 403, 404, 406, 409, 422, 423, 429]));
        }
        foreach ($this->relations->opened($at) as $relation) {
            $keys = [...self::keys(), 'minItems' => 1];
            $isRelationPaid = $isPaid || Subscription::isPaid($this->panel->tenancy, $this->relations->relatedBy($at, $relation));
            $paths["{$record}/relationships/{$relation}"] = [
                'post' => self::gated($isRelationPaid, $this->operation($at, "relationships.{$relation}.attach", "Attach records of `{$relation}`", [
                    'parameters' => [$key],
                    'requestBody' => self::body(self::closed(['keys' => $keys, 'input' => ['type' => 'object', 'description' => 'The join row\'s input, as the attach form takes it.']], ['keys'])),
                    'responses' => self::responses([204 => ['description' => 'The records are linked as asked.']], [401, 403, 404, 422, 429]),
                ])),
                'delete' => self::gated($isRelationPaid, $this->operation($at, "relationships.{$relation}.detach", "Detach records of `{$relation}`", [
                    'parameters' => [$key],
                    'requestBody' => self::body(self::closed(['keys' => $keys], ['keys'])),
                    'responses' => self::responses([200 => self::json('The outcome of each record.', self::ref('ActionRunResult'))], [401, 403, 404, 422, 429]),
                ])),
            ];
        }

        return $paths;
    }

    /** @return Json */
    private function list(Exposed $at): array
    {
        $slug = $at->resource->slug();
        $text = ['type' => 'string'];
        $whole = ['type' => 'integer', 'minimum' => 1];

        return $this->operation($at, 'list', "List the {$slug}", [
            'parameters' => [
                self::parameter('query', 'search', 'The search across the table\'s searchable columns.', $text),
                self::parameter('query', 'sort', 'Comma-separated columns, at most five, each prefixed with `-` when descending.', $text),
                self::parameter('query', 'page', 'The page.', $whole),
                self::parameter('query', 'cursor', 'The cursor of a cursor paginator\'s page.', $text),
                self::parameter('query', 'per_page', 'The page\'s size.', $whole),
                self::parameter('query', 'tab', 'One of the list\'s tabs, by name.', $text),
                self::parameter('query', 'lens', 'One of the resource\'s lenses, by name, in place of a tab.', $text),
                self::parameter('query', 'locale', 'The content locale that translatable columns show, as in `vi`.', $text),
                self::parameter('query', 'group', 'One of the list\'s groups, prefixed with `-` for the groups from the highest value down.', $text),
                self::parameter('query', 'summaries', '`true` for the summaries of the columns that the list sums up.', ['type' => 'boolean']),
                [...self::parameter('query', 'filter', 'Each filter\'s value by its name, as `filter[status]=published`.', ['type' => 'object']), 'style' => 'deepObject', 'explode' => true],
            ],
            'responses' => self::responses([200 => self::json('The page of records.', [
                'allOf' => [self::ref('RecordPage'), ['properties' => ['data' => ['items' => self::ref("{$slug}.row")]]]],
            ])], [401, 403, 404, 422, 429]),
        ]);
    }

    /**
     * An operation that asks for the record's version, of a resource whose records have one.
     *
     * @param  list<Json>  $parameters
     * @param  Json|null  $body
     * @param  array<int, Json>  $answers
     * @param  list<int>  $problems
     * @return Json
     */
    private function overVersion(Exposed $at, string $ifMatch, string $id, string $summary, array $parameters, ?array $body, array $answers, array $problems): array
    {
        return $this->operation($at, $id, $summary, [
            'parameters' => [...$parameters, ...($at->isVersioned() ? [self::parameter('header', 'If-Match', $ifMatch)] : [])],
            ...($body === null ? [] : ['requestBody' => $body]),
            'responses' => self::responses($answers, [...$problems, ...($at->isVersioned() ? [412, 428] : [])]),
        ]);
    }

    /**
     * @param  Json  $rest
     * @return Json
     */
    private function operation(Exposed $at, string $id, string $summary, array $rest): array
    {
        $slug = $at->resource->slug();
        $parent = $at->resource->parentResource() === null ? [] : [self::parameter('path', 'parent_key', 'The key of the parent record.')];
        /** @var list<Json> $own */
        $own = $rest['parameters'] ?? [];

        return ['tags' => [$slug], 'summary' => $summary, 'operationId' => "{$slug}.{$id}", ...$rest, 'parameters' => [...$parent, ...$own]];
    }

    /**
     * @param  Json  $operation
     * @return Json With the answer to a tenant that has yet to pay.
     */
    private static function gated(bool $isPaid, array $operation): array
    {
        /** @var array<int, Json> $answers */
        $answers = (array) $operation['responses'];

        return $isPaid ? [...$operation, 'responses' => self::responses($answers, [402])] : $operation;
    }

    /** @return Json */
    private static function selection(): array
    {
        return [
            'description' => 'The records to run on: their keys, or all those that the filters and the search find but the excepted keys.',
            'oneOf' => [
                self::closed(['keys' => self::keys()], ['keys']),
                self::closed([
                    'all' => ['const' => true],
                    'filters' => ['type' => 'object'],
                    'search' => ['type' => 'string'],
                    'tab' => ['type' => 'string', 'description' => 'One of the list\'s tabs, by name.'],
                    'lens' => ['type' => 'string', 'description' => 'One of the resource\'s lenses, by name, in place of a tab.'],
                    'except' => self::keys(),
                ], ['all']),
            ],
        ];
    }

    /** @return Json */
    private static function keys(): array
    {
        return ['type' => 'array', 'items' => ['type' => 'string']];
    }

    /**
     * @param  array<string, Json>  $properties
     * @param  list<string>  $required
     * @return Json
     */
    private static function closed(array $properties, array $required = []): array
    {
        return ['type' => 'object', 'properties' => $properties, ...($required === [] ? [] : ['required' => $required]), 'additionalProperties' => false];
    }

    /** @return array{'$ref': string} */
    private static function ref(string $name): array
    {
        return ['$ref' => "#/components/schemas/{$name}"];
    }

    /**
     * @param  Json  $schema
     * @return Json
     */
    private static function parameter(string $in, string $name, string $description, array $schema = ['type' => 'string']): array
    {
        return ['name' => $name, 'in' => $in, 'description' => $description, 'required' => $in === 'path', 'schema' => $schema];
    }

    /**
     * @param  Json  $schema
     * @return Json
     */
    private static function body(array $schema): array
    {
        return ['required' => true, 'content' => ['application/json' => ['schema' => $schema]]];
    }

    /**
     * @param  Json  $schema
     * @return Json
     */
    private static function json(string $description, array $schema, bool $hasTag = false): array
    {
        return [
            'description' => $description,
            ...($hasTag ? ['headers' => ['ETag' => ['description' => 'The record\'s version, which `If-Match` sends back.', 'required' => true, 'schema' => ['type' => 'string']]]] : []),
            'content' => ['application/json' => ['schema' => $schema]],
        ];
    }

    /**
     * @param  array<int, Json>  $answers
     * @param  list<int>  $problems
     */
    private static function responses(array $answers, array $problems): object
    {
        $responses = $answers + array_fill_keys($problems, ['$ref' => '#/components/responses/Problem']);
        ksort($responses);

        return (object) $responses;
    }

    /** @return array<string, mixed> The contract's definitions that the document refers to. */
    private static function contract(): array
    {
        $schemas = [
            // A page's record has more under keys that start with `$`, which the API leaves out.
            'Record' => ['description' => 'A record\'s attributes, by name.', 'type' => 'object'],
            // The contract lists every icon, which a client that draws none has no use for.
            'Icon' => ['description' => 'An icon\'s name.', 'type' => 'string'],
        ];
        foreach (self::CONTRACT as $file => $names) {
            $path = dirname(__DIR__, 2)."/resources/contract/v1/{$file}.schema.json";
            $contract = json_decode((string) file_get_contents($path), flags: JSON_THROW_ON_ERROR);
            $definitions = is_object($contract) ? get_object_vars($contract)['$defs'] ?? null : null;
            foreach ($names as $name) {
                $definition = (is_object($definitions) ? get_object_vars($definitions)[$name] ?? null : null) ?? throw new RuntimeException("The contract has no [{$name}] in {$path}.");
                $schemas[$name] = self::local($definition);
            }
        }

        return $schemas;
    }

    /** The definition with its references to the document's own components. */
    private static function local(mixed $schema): mixed
    {
        if (is_array($schema)) {
            return array_map(self::local(...), $schema);
        }
        if (! is_object($schema)) {
            return $schema;
        }
        $local = [];
        foreach (get_object_vars($schema) as $key => $value) {
            $name = $key === '$ref' && is_string($value) ? substr($value, (int) strrpos($value, '/') + 1) : null;
            $local[$key] = $name === null ? self::local($value) : self::ref($name === 'ResourceRecord' ? 'Record' : $name)['$ref'];
        }

        return (object) $local;
    }
}
