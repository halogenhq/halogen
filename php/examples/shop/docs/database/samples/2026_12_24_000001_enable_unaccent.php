<?php

declare(strict_types=1);

// #region tables/search/4
use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::ensureExtensionExists('unaccent');
    }
};
// #endregion tables/search/4
