<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Ai\ProgramOperation;

/**
 * The tools that AI clients call, in the order that a listing has them.
 *
 * @internal
 */
enum Tool: string
{
    case DescribeResources = 'describe-resources';
    case ListRecords = 'list-records';
    case GetRecord = 'get-record';
    case SearchRecords = 'search-records';
    case CreateRecord = 'create-record';
    case UpdateRecord = 'update-record';
    case DeleteRecord = 'delete-record';
    case RunAction = 'run-action';

    private const string RESOURCE = 'The resource slug from describe-resources.';

    public function title(): string
    {
        return match ($this) {
            self::DescribeResources => 'Describe resources',
            self::ListRecords => 'List records',
            self::GetRecord => 'Get a record',
            self::SearchRecords => 'Search records',
            self::CreateRecord => 'Create a record',
            self::UpdateRecord => 'Update a record',
            self::DeleteRecord => 'Delete a record',
            self::RunAction => 'Run an action',
        };
    }

    public function description(): string
    {
        return match ($this) {
            self::DescribeResources => 'Describes the admin panel\'s resources that you may reach, or the one you name: what each holds, its fields with the JSON Schema of their values and their options, the filters, sorts and search of its list, the JSON Schemas of what create-record and update-record take, its actions, and the tools that apply to it. Call it before you list, read or write a resource\'s records.',
            self::ListRecords => 'Lists a page of a resource\'s records, as its list in the admin panel does: in one of its tabs or lenses, searched, filtered, sorted and grouped by what describe-resources says the list offers, each with its key, its title and its attributes, and with `summaries`, its columns\' summaries of the page and of every record that matches. To count the records that match, ask for one with `per_page` 1 and read `count`. Long texts come cut, with their length: get-record with `field` reads one whole. Pass `next` back as `cursor`, alone, for the next page.',
            self::GetRecord => 'Reads one record of a resource as the admin panel\'s View page shows it, with its `version`, which update-record takes, and the related records that get-record reads in turn. Long texts come cut, with their length: name one attribute in `field` to read it whole.',
            self::SearchRecords => 'Searches the records of every resource that you may search, as the admin panel\'s global search does, and gives each record found with its resource and key, which get-record reads.',
            self::CreateRecord => 'Creates a record of a resource from `values`, by field name, as the JSON Schema of the resource\'s `create` in describe-resources describes them. Invalid values answer each field\'s error, and nothing is written.',
            self::UpdateRecord => 'Saves the fields in `values` of a record, and leaves its others as they are, as the JSON Schema of the resource\'s `update` in describe-resources describes them. `version` is the one get-record gave: when someone saved the record since, nothing is written, and the error holds the record\'s current values and version to read before you try again. Invalid values answer each field\'s error.',
            self::DeleteRecord => 'Deletes a record of a resource, as the admin panel\'s delete action does, once the user confirms it.',
            self::RunAction => 'Runs an action of a resource, as describe-resources lists it with the JSON Schema of its `input`: one that runs on a record takes its key in `keys`, a bulk action takes the keys of its records in `keys` or a `selection`, and one of the resource as a whole takes none. Without `resource`, it runs an action of the admin panel that describe-resources lists in `panelActions`. With `relationship` and `record`, it links the related records in `keys` to the record or unlinks them, by one of the relationship\'s actions that describe-resources lists, and an attach takes the join row\'s values in `input`. An action that requires versions takes the `version` that get-record gave, or the `versions` of a selection by key. An action that can\'t be undone, and an unlink, asks the user to confirm it first. The result holds the action\'s outcome on each record and its data.',
        };
    }

    /** What the tool asks of a resource, or null for a tool that any open operation gives. */
    public function operation(): ?ProgramOperation
    {
        return match ($this) {
            self::DescribeResources, self::RunAction => null,
            self::ListRecords, self::SearchRecords => ProgramOperation::ViewAny,
            self::GetRecord => ProgramOperation::View,
            self::CreateRecord => ProgramOperation::Create,
            self::UpdateRecord => ProgramOperation::Update,
            self::DeleteRecord => ProgramOperation::Delete,
        };
    }

    public function writes(): bool
    {
        return ! in_array($this, [self::DescribeResources, self::ListRecords, self::GetRecord, self::SearchRecords], true);
    }

    /** Whether the same call again changes nothing more. */
    public function isIdempotent(): bool
    {
        return in_array($this, [self::UpdateRecord, self::DeleteRecord], true);
    }

    /** @return array<string, Argument> By name. */
    public function arguments(): array
    {
        $resource = new Argument(ArgumentType::Text, self::RESOURCE, isRequired: true);
        $parent = new Argument(ArgumentType::Key, 'For a nested resource, the key of the parent record.');
        $key = new Argument(ArgumentType::Key, 'The record key from list-records, get-record or search-records.', isRequired: true);
        $values = new Argument(ArgumentType::Map, 'The fields to save, by name.', isRequired: true);

        return match ($this) {
            self::DescribeResources => ['resource' => new Argument(ArgumentType::Text, self::RESOURCE)],
            self::ListRecords => [
                'resource' => $resource,
                'parent' => $parent,
                'tab' => new Argument(ArgumentType::Text, 'A tab from describe-resources, by name.'),
                'lens' => new Argument(ArgumentType::Text, 'A lens from describe-resources, by name, in place of a tab.'),
                'search' => new Argument(ArgumentType::Text, 'Words that each record matches.', bounds: ['maxLength' => 1000]),
                'filters' => new Argument(ArgumentType::Map, 'Values by filter name, following the schemas in describe-resources.'),
                'sort' => new Argument(ArgumentType::Text, 'Comma-separated columns. Prefix a column with - for descending order.'),
                'group' => new Argument(ArgumentType::Text, 'A group name. Prefix it with - for descending order.'),
                'summaries' => new Argument(ArgumentType::Flag, 'Include column summaries.'),
                'per_page' => new Argument(ArgumentType::PageSize, ''),
                'cursor' => new Argument(ArgumentType::Text, "The previous page's next value. Omit the other list options."),
            ],
            self::GetRecord => ['resource' => $resource, 'parent' => $parent, 'key' => $key, 'field' => new Argument(ArgumentType::Text, 'One attribute to read in full.')],
            self::SearchRecords => ['query' => new Argument(ArgumentType::Text, '', isRequired: true, bounds: ['minLength' => 1, 'maxLength' => 1000])],
            self::CreateRecord => ['resource' => $resource, 'parent' => $parent, 'values' => $values],
            self::UpdateRecord => ['resource' => $resource, 'parent' => $parent, 'key' => $key, 'version' => new Argument(ArgumentType::Key, 'The version from get-record.'), 'values' => $values],
            self::DeleteRecord => [
                'resource' => $resource,
                'parent' => $parent,
                'key' => $key,
                'version' => new Argument(ArgumentType::Key, 'The version from get-record. The delete fails as stale once the record changed since.'),
            ],
            self::RunAction => [
                'resource' => new Argument(ArgumentType::Text, self::RESOURCE),
                'parent' => $parent,
                'action' => new Argument(ArgumentType::Text, 'The action name from describe-resources.', isRequired: true),
                'keys' => new Argument(ArgumentType::Keys, 'Record keys for a record or bulk action.'),
                'selection' => new Argument(ArgumentType::Selection, 'Choose keys or set all to select matching records, excluding the keys in except.'),
                'input' => new Argument(ArgumentType::Map, 'Action input following the schema in describe-resources.'),
                'version' => new Argument(ArgumentType::Key, 'The version from get-record.'),
                'versions' => new Argument(ArgumentType::Map, 'Record versions by key.'),
                'relationship' => new Argument(ArgumentType::Text, 'A relationship from describe-resources, whose related records in keys the action links to the record or unlinks from it: attach, associate, detach or dissociate.'),
                'record' => new Argument(ArgumentType::Key, "With relationship, the key of the resource's record whose relation changes."),
            ],
        };
    }

    /**
     * @param  list<string>  $slugs  The resources that it applies to.
     * @return array<string, mixed>
     */
    public function input(array $slugs): array
    {
        $arguments = $this->arguments();
        $properties = array_map(fn (Argument $argument): array => $argument->schema(), $arguments);
        if ($slugs === []) {
            unset($properties['resource']);
        } elseif (isset($arguments['resource'])) {
            $properties['resource']['enum'] = $arguments['resource']->isRequired ? $slugs : [...$slugs, null];
        }
        $required = array_keys(array_filter($arguments, fn (Argument $argument): bool => $argument->isRequired));

        return ['type' => 'object', 'properties' => $properties, ...($required === [] ? [] : ['required' => $required]), 'additionalProperties' => false];
    }

    /** @return array<string, mixed> Of what it answers, and of its errors. */
    public function output(): array
    {
        $text = ['type' => 'string'];
        $orNull = ['type' => ['string', 'null']];
        $objects = ['type' => 'array', 'items' => ['type' => 'object']];
        $answers = match ($this) {
            self::DescribeResources => [['resources' => $objects, 'panelActions' => $objects]],
            self::ListRecords => [[
                'resource' => $text,
                'records' => $objects,
                'count' => ['type' => ['integer', 'null']],
                'countIsCapped' => ['type' => 'boolean'],
                'next' => $orNull,
                'groups' => ['type' => ['array', 'null']],
                'summaries' => ['type' => ['object', 'null']],
            ]],
            self::GetRecord => [
                ['resource' => $text, 'key' => $text, 'field' => $text, 'value' => (object) []],
                ['resource' => $text, 'key' => $text, 'title' => $text, 'attributes' => ['type' => 'object'], 'version' => ['type' => ['string', 'integer', 'null']], 'related' => $objects],
            ],
            self::SearchRecords => [['results' => $objects]],
            self::CreateRecord, self::UpdateRecord => [['resource' => $text, 'key' => $text, 'title' => $text]],
            self::DeleteRecord => [['resource' => $text, 'key' => $text, 'deleted' => ['type' => 'boolean']]],
            self::RunAction => [
                ['resource' => $orNull, 'action' => $text, 'queued' => ['type' => 'boolean'], 'run' => $text, 'label' => $text, 'records' => ['type' => 'integer']],
                ['resource' => $orNull, 'action' => $text, 'outcomes' => $objects, 'data' => (object) []],
            ],
        };

        return ['type' => 'object', 'anyOf' => array_map(
            fn (array $properties): array => ['type' => 'object', 'properties' => $properties, 'required' => array_keys($properties)],
            [...$answers, ['error' => $text, 'message' => $text]],
        )];
    }
}
