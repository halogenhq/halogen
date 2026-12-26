<?php

declare(strict_types=1);

// #region tables/search/9
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        if (DB::getDriverName() !== 'pgsql') {
            return;
        }

        Schema::ensureExtensionExists('pg_trgm');
        Schema::ensureExtensionExists('unaccent');
        DB::statement(<<<'SQL'
            create or replace function immutable_unaccent(text) returns text
            language sql immutable parallel safe strict
            as $$ select public.unaccent('public.unaccent'::regdictionary, $1) $$
            SQL);
        DB::statement('create index customers_email_trigram on customers using gin (immutable_unaccent(email) gin_trgm_ops)');
        DB::statement('analyze customers');
    }
};
// #endregion tables/search/9
