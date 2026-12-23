<?php

declare(strict_types=1);

// #region tables/search/stored-vector-migration
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

return new class extends Migration
{
    public function up(): void
    {
        if (DB::getDriverName() !== 'pgsql') {
            return;
        }

        DB::statement(<<<'SQL'
            alter table products add column search_vector tsvector generated always as (
                to_tsvector('english', coalesce(name, '')) || to_tsvector('english', coalesce(description, ''))
            ) stored
            SQL);
        DB::statement('create index products_search_vector on products using gin (search_vector)');
    }
};
// #endregion tables/search/stored-vector-migration
