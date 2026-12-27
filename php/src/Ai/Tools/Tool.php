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
            self::DescribeResources => 'Describes the resources that you may reach, or the one you name: its fields, its list\'s tabs, lenses, filters, sorts and groups, what a create and an update take, its actions and relationships, and the tools that apply to it, with JSON Schemas. Call it before you filter or sort a list, write a record or run an action.',
            self::ListRecords => 'Lists a page of a resource\'s records, as its list in the admin panel does, each with its key, title, `url` and attributes. To count the records that match, ask for one with `per_page` 1 and read `count`. A long text comes cut, with its length.',
            self::GetRecord => 'Reads one record as its View page shows it, with its `url`, its `version`, which a write sends back, and its related records. A long text comes cut, with its length: name the attribute in `field` to read it whole.',
            self::SearchRecords => 'Searches every resource that you may search for records by their words, and gives the resource, key, title and `url` of each.',
            self::CreateRecord => 'Creates a record from `values`, as the resource\'s `create` schema describes them. An invalid value is refused with its field\'s error, and nothing is written.',
            self::UpdateRecord => 'Saves the fields in `values` of a record, as the resource\'s `update` schema describes them, and leaves its others as they are. When someone saved the record since `version`, nothing is written, and the error holds its current values and version. An invalid value is refused with its field\'s error.',
            self::DeleteRecord => 'Deletes a record, once the user confirms it.',
            self::RunAction => 'Runs an action of a resource: one on a record takes its key in `keys`, a bulk action takes `keys` or a `selection`, and one of the resource as a whole takes neither. Without `resource`, it runs one of the admin panel\'s own `panelActions`. With `relationship` and `record`, it links the related records in `keys` to the record or unlinks them. An action that requires versions takes `version`, or `versions` by key for a bulk action. The user confirms an unlink and what can\'t be undone first. The answer gives the outcome on each record.',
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
        $resource = new Argument(ArgumentType::Text, '', isRequired: true);
        $parent = new Argument(ArgumentType::Key, 'For a nested resource, the key of the parent record.');
        $key = new Argument(ArgumentType::Key, 'The record\'s key.', isRequired: true);
        $values = new Argument(ArgumentType::Map, 'The fields to save, by name.', isRequired: true);

        return match ($this) {
            self::DescribeResources => ['resource' => new Argument(ArgumentType::Text, '')],
            self::ListRecords => [
                'resource' => $resource,
                'parent' => $parent,
                'tab' => new Argument(ArgumentType::Text, 'A tab, by name.'),
                'lens' => new Argument(ArgumentType::Text, 'A lens, by name, in place of a tab.'),
                'search' => new Argument(ArgumentType::Text, 'Words that each record matches.', bounds: ['maxLength' => 1000]),
                'filters' => new Argument(ArgumentType::Map, 'Values by filter name, as describe-resources gives their schemas.'),
                'sort' => new Argument(ArgumentType::Text, 'Comma-separated columns, each after a - for descending order.'),
                'group' => new Argument(ArgumentType::Text, 'A group, by name, after a - for descending order.'),
                'summaries' => new Argument(ArgumentType::Flag, 'Include the columns\' summaries.'),
                'per_page' => new Argument(ArgumentType::PageSize, ''),
                'cursor' => new Argument(ArgumentType::Text, "The previous page's next value. Omit the other list options."),
            ],
            self::GetRecord => ['resource' => $resource, 'parent' => $parent, 'key' => $key, 'field' => new Argument(ArgumentType::Text, 'One attribute to read whole.')],
            self::SearchRecords => ['query' => new Argument(ArgumentType::Text, '', isRequired: true, bounds: ['minLength' => 1, 'maxLength' => 1000])],
            self::CreateRecord => ['resource' => $resource, 'parent' => $parent, 'values' => $values],
            self::UpdateRecord => ['resource' => $resource, 'parent' => $parent, 'key' => $key, 'version' => new Argument(ArgumentType::Key, 'The record\'s version, as it was read.'), 'values' => $values],
            self::DeleteRecord => [
                'resource' => $resource,
                'parent' => $parent,
                'key' => $key,
                'version' => new Argument(ArgumentType::Key, 'The record\'s version, as it was read. A change since then refuses the delete.'),
            ],
            self::RunAction => [
                'resource' => new Argument(ArgumentType::Text, 'The resource that has the action. Leave it out for an action of the admin panel alone.'),
                'parent' => $parent,
                'action' => new Argument(ArgumentType::Text, 'The action\'s name from describe-resources.', isRequired: true),
                'keys' => new Argument(ArgumentType::Keys, 'The keys of the records.'),
                'selection' => new Argument(ArgumentType::Selection, 'Records by their keys, or all that match but those in except.'),
                'input' => new Argument(ArgumentType::Map, 'Values as the action\'s schema in describe-resources gives them.'),
                'version' => new Argument(ArgumentType::Key, 'The record\'s version, as it was read.'),
                'versions' => new Argument(ArgumentType::Map, 'Record versions by key.'),
                'relationship' => new Argument(ArgumentType::Text, 'A relationship from describe-resources, whose action is attach, associate, detach or dissociate.'),
                'record' => new Argument(ArgumentType::Key, 'With relationship, the key of the record whose relation changes.'),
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
                ['resource' => $text, 'key' => $text, 'title' => $text, 'url' => $orNull, 'attributes' => ['type' => 'object'], 'version' => ['type' => ['string', 'integer', 'null']], 'related' => $objects],
            ],
            self::SearchRecords => [['results' => $objects]],
            self::CreateRecord, self::UpdateRecord => [['resource' => $text, 'key' => $text, 'title' => $text, 'url' => $orNull, 'saved' => ['type' => 'boolean'], 'version' => ['type' => ['string', 'integer', 'null']]]],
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
