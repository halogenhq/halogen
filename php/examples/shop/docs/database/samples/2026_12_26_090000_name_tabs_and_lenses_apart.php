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
        $this->nameApartIn('halogen_screens', 'screen');
        $this->nameApartIn('halogen_conversation_messages', 'steps');
    }

    private function nameApartIn(string $table, string $column): void
    {
        foreach (DB::table($table)->select('id', $column)->lazyById(100) as $row) {
            $text = $row->{$column};
            if (! is_string($text)) {
                continue;
            }
            $value = json_decode(Crypt::decryptString($text), true, flags: JSON_THROW_ON_ERROR);
            $value = json_encode($this->nameApart($value), JSON_THROW_ON_ERROR);
            DB::table($table)->where('id', $row->id)->update([$column => Crypt::encryptString($value)]);
        }
    }

    private function nameApart(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        $value = array_map($this->nameApart(...), $value);
        if (isset($value['resource'], $value['read']) && is_string($value['read'])) {
            $member = in_array($value['read'], self::LENSES, true) ? 'lens' : 'tab';
            $value[$member] = $value['read'];
            unset($value['read']);
        }

        return $value;
    }
};
// #endregion upgrade/0-8/tab-or-lens
