<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Halogen\Resource;
use Halogen\Support\RecordKey;
use Illuminate\Database\Connection;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * A record of a store, between the panel and the store.
 *
 * @internal
 */
final class StoredRecord
{
    /**
     * The record as the store returned it, which the panel treats as one that a query read.
     *
     * @template TRecord of Model
     *
     * @param  TRecord  $record
     * @return TRecord
     */
    public static function of(Model $record): Model
    {
        $record->exists = true;

        return $record->syncOriginal();
    }

    /**
     * Where a write of the resource's records runs.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function connection(Resource $resource, ?Model $record = null): Connection
    {
        return $resource->recordStore() === null ? ($record ?? new ($resource->model()))->getConnection() : app(StoreConnection::class);
    }

    /** @return RecordStore<Model>|null */
    public static function storeOf(object $hooks): ?RecordStore
    {
        /** @var RecordStore<Model>|null */
        return $hooks instanceof Resource ? $hooks->recordStore() : null;
    }

    /**
     * Reads again what a write of the host's own left of the record. Whether the store still has it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function reread(Resource $resource, Model $record): bool
    {
        $kept = $resource->scopedQuery()->whereKey($record->getKey())->first();
        if ($kept !== null) {
            $record->setRawAttributes($kept->getAttributes(), sync: true);
        }

        return $kept !== null;
    }

    /**
     * That of the record as the store returned it, whatever the form changed since.
     *
     * @param  VersionsRecords<Model>  $store
     */
    public static function version(VersionsRecords $store, Model $record): string
    {
        return $store->version($record->newInstance()->setRawAttributes($record->getRawOriginal(), sync: true));
    }

    /** @param RecordStore<Model> $store */
    public static function create(RecordStore $store, Model $record): Model
    {
        if (! $store instanceof CreatesRecords) {
            throw self::unable($store, CreatesRecords::class);
        }
        $created = self::of($store->create($record));
        $created->wasRecentlyCreated = true;
        app(StoreConnection::class)->wrote();

        return $created;
    }

    /**
     * @param  RecordStore<Model>  $store
     * @param  bool  $isChecked  Whether the store compares the version that the user edited.
     *
     * @throws StaleSave<Model>
     */
    public static function save(RecordStore $store, Model $record, bool $isChecked = true): void
    {
        if (! $store instanceof UpdatesRecords) {
            throw self::unable($store, UpdatesRecords::class);
        }
        $saved = $store->update((string) RecordKey::of($record->getOriginal($record->getKeyName())), $record, $store instanceof VersionsRecords && $isChecked ? self::version($store, $record) : null);
        app(StoreConnection::class)->wrote();
        $record->setRawAttributes($saved->getAttributes(), sync: true);
    }

    /** @param RecordStore<Model> $store */
    public static function delete(RecordStore $store, Model $record): bool
    {
        if (! $store instanceof DeletesRecords) {
            throw self::unable($store, DeletesRecords::class);
        }
        $store->delete((string) RecordKey::of($record->getKey()));
        $record->exists = false;
        app(StoreConnection::class)->wrote();

        return true;
    }

    /** @param RecordStore<Model> $store */
    private static function unable(RecordStore $store, string $interface): LogicException
    {
        return new LogicException($store::class." can't do this: implement {$interface}.");
    }
}
