<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_import_rows', function (Blueprint $table): void {
            $table->ulid('import_id');
            $table->unsignedInteger('line');
            $table->text('error')->nullable();
            $table->timestamp('created_at')->index();
            $table->primary(['import_id', 'line']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_import_rows');
    }
};
