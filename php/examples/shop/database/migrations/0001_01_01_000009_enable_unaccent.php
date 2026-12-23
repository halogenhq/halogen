<?php

declare(strict_types=1);

// #region reference/databases/1
// #region tables/search/4
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        if (Schema::getConnection()->getDriverName() === 'pgsql') {
            Schema::ensureExtensionExists('unaccent');
        }
    }
};
// #endregion tables/search/4
// #endregion reference/databases/1
