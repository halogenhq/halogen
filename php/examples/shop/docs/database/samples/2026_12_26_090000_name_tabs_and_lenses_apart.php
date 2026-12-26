<?php

declare(strict_types=1);

// #region upgrade/0-8/tab-or-lens
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\DB;

return new class extends Migration
{
    // The names of your lenses. Any other name is a tab's.
    private const array LENSES = ['low-stock'];

    public function up(): void
    {
        $this->renameInScreens($this->nameApart(...));
    }

    public function down(): void
    {
        $this->renameInScreens($this->nameTogether(...));
    }

    /**
     * @param  array<mixed>  $object
     * @return array<mixed>
     */
    private function nameApart(array $object): array
    {
        if (is_string($object['read'] ?? null)) {
            $member = in_array($object['read'], self::LENSES, true) ? 'lens' : 'tab';
            $object[$member] = $object['read'];
            unset($object['read']);
        }

        return $object;
    }

    /**
     * @param  array<mixed>  $object
     * @return array<mixed>
     */
    private function nameTogether(array $object): array
    {
        $name = $object['tab'] ?? $object['lens'] ?? null;
        unset($object['tab'], $object['lens']);

        return $name === null ? $object : [...$object, 'read' => $name];
    }

    /** @param Closure(array<mixed>): array<mixed> $rename */
    private function renameInScreens(Closure $rename): void
    {
        foreach (['halogen_screens' => 'screen', 'halogen_conversation_messages' => 'steps'] as $table => $column) {
            foreach (DB::table($table)->select('id', $column)->lazyById(100) as $row) {
                $text = $row->{$column};
                if (! is_string($text)) {
                    continue;
                }
                $value = json_decode(Crypt::decryptString($text), true, flags: JSON_THROW_ON_ERROR);
                $value = json_encode($this->renamed($value, $rename), JSON_THROW_ON_ERROR);
                DB::table($table)->where('id', $row->id)->update([$column => Crypt::encryptString($value)]);
            }
        }
    }

    /** @param Closure(array<mixed>): array<mixed> $rename */
    private function renamed(mixed $value, Closure $rename): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        $value = array_map(fn (mixed $member): mixed => $this->renamed($member, $rename), $value);

        return isset($value['resource']) ? $rename($value) : $value;
    }
};
// #endregion upgrade/0-8/tab-or-lens
