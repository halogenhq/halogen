<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_operations_runs', function (Blueprint $table): void {
            $table->id();
            $table->string('run_id')->unique();
            $table->string('kind');
            $table->string('name');
            $table->string('label');
            $table->string('connection')->nullable();
            $table->string('queue')->nullable();
            $table->unsignedInteger('attempts')->nullable();
            $table->string('outcome');
            $table->unsignedBigInteger('duration_ms')->nullable();
            $table->timestamp('started_at', 3)->nullable();
            $table->timestamp('finished_at', 3)->nullable()->index();
            $table->string('panel')->nullable();
            $table->string('tenant')->nullable();
            $table->string('user_id')->nullable();
            $table->index(['kind', 'name', 'id']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_operations_runs');
    }
};
