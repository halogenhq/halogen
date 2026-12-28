<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Stores\StoredRecord;
use Illuminate\Database\Eloquent\Model;
use SensitiveParameter;

/** @template TModel of Model */
trait HasWriteHooks
{
    /**
     * Changes the values that the form starts with on a record.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeFill(Model $record, array $attributes): array
    {
        return $attributes;
    }

    /**
     * Changes the validated values before they fill a new record.
     *
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeCreate(array $attributes): array
    {
        return $attributes;
    }

    /**
     * Changes the validated values before they fill the record.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public function mutateBeforeSave(Model $record, array $attributes): array
    {
        return $attributes;
    }

    /**
     * Each hook runs in the write's transaction, which an exception rolls back.
     *
     * @param  TModel  $record
     */
    public function beforeCreate(Model $record): void {}

    /**
     * Saves the new record. Another record may take its place, such as the tag of the same name. The panel links it as it
     * would the new one, and refuses one of another tenant.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $inputs  The valid values that no column holds, as `onInputs()` takes them.
     * @return TModel
     */
    public function createRecord(Model $record, #[SensitiveParameter] array $inputs): Model
    {
        $store = StoredRecord::storeOf($this);
        if ($store !== null) {
            /** @var TModel */
            return StoredRecord::create($store, $record);
        }
        $record->saveOrFail();

        return $record;
    }

    /** @param TModel $record */
    public function afterCreate(Model $record): void {}

    /** @param TModel $record The record with its changes, which it hasn't saved yet. */
    public function beforeSave(Model $record): void {}

    /**
     * Writes the record with its changes. The write may go elsewhere, through a query or a service of the host's.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $inputs  The valid values that no column holds, as `onInputs()` takes them.
     */
    public function saveRecord(Model $record, #[SensitiveParameter] array $inputs): void
    {
        $store = StoredRecord::storeOf($this);
        $store === null ? $record->saveOrFail() : StoredRecord::save($store, $record, ! $this instanceof Resource || $this->hasVersionCheck());
    }

    /** @param TModel $record */
    public function afterSave(Model $record): void {}

    /**
     * Runs after `afterCreate()` and `afterSave()` with the valid values that no column holds, as in
     * `$order->input('send_confirmation')`. `$record->wasRecentlyCreated` tells a create.
     *
     * @param  TModel  $record
     * @param  array<string, mixed>  $inputs
     */
    public function onInputs(Model $record, #[SensitiveParameter] array $inputs): void {}

    /** @param TModel $record */
    public function beforeDelete(Model $record): void {}

    /**
     * Deletes the record. Another write may take its place, such as one that keeps the row and empties it. False refuses
     * the delete.
     *
     * @param  TModel  $record
     */
    public function deleteRecord(Model $record): bool
    {
        $store = StoredRecord::storeOf($this);

        return $store === null ? $record->delete() === true : StoredRecord::delete($store, $record);
    }

    /** @param TModel $record */
    public function afterDelete(Model $record): void {}

    /**
     * What tells the user that the record was created, or null for nothing.
     *
     * @param  TModel  $record
     * @param  Notification  $notification  The panel's own.
     */
    public function createdNotification(Model $record, Notification $notification): ?Notification
    {
        return $notification;
    }

    /**
     * What tells the user that the record was saved, or null for nothing.
     *
     * @param  TModel  $record
     * @param  Notification  $notification  The panel's own.
     */
    public function savedNotification(Model $record, Notification $notification): ?Notification
    {
        return $notification;
    }
}
