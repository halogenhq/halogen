<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

/** What finds "Phở" by "pho" in the posts, and a part of an address or of a name in the subscribers. */
return new class extends Migration
{
    public function up(): void
    {
        match (DB::getDriverName()) {
            'pgsql' => $this->postgres(),
            'mysql', 'mariadb' => Schema::table('posts', fn (Blueprint $table) => $table->fullText(['title', 'slug', 'excerpt', 'content'])),
            default => null,
        };
    }

    private function postgres(): void
    {
        // Dropping the tables leaves the configuration and the function behind.
        foreach ([
            'create extension if not exists pg_trgm',
            'create extension if not exists unaccent',
            'drop text search configuration if exists english_unaccent cascade',
            'create text search configuration english_unaccent (copy = english)',
            'alter text search configuration english_unaccent alter mapping for hword, hword_part, word with unaccent, english_stem',
            // An index calls immutable functions alone, on a search path that names no schema.
            "create or replace function immutable_unaccent(text) returns text language sql immutable parallel safe strict as $$ select public.unaccent('public.unaccent'::regdictionary, $1) $$",
            <<<'SQL'
                alter table posts add column search_vector tsvector generated always as (
                    to_tsvector('english_unaccent', coalesce(title, ''))
                    || to_tsvector('english_unaccent', coalesce(slug, ''))
                    || to_tsvector('english_unaccent', coalesce(excerpt, ''))
                    || to_tsvector('english_unaccent', coalesce(content, ''))
                ) stored
                SQL,
            'create index posts_search_vector on posts using gin (search_vector)',
            'create index subscribers_email_trigram on subscribers using gin (immutable_unaccent(email) gin_trgm_ops)',
            'create index subscribers_first_name_trigram on subscribers using gin (immutable_unaccent(first_name) gin_trgm_ops)',
            'create index subscribers_last_name_trigram on subscribers using gin (immutable_unaccent(last_name) gin_trgm_ops)',
        ] as $statement) {
            DB::statement($statement);
        }
    }
};
