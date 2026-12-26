<?php

declare(strict_types=1);

// #region upgrade/0-8/record-title
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('halogen_activity_log', function (Blueprint $table): void {
            $table->text('record_title')->nullable()->after('record_key');
        });
    }

    public function down(): void
    {
        Schema::table('halogen_activity_log', function (Blueprint $table): void {
            $table->dropColumn('record_title');
        });
    }
};
// #endregion upgrade/0-8/record-title
