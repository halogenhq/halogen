<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('mechanics', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->timestamps();
        });
        Schema::create('repairs', function (Blueprint $table) {
            $table->id();
            $table->string('title');
            $table->text('notes')->nullable();
            $table->string('stage')->nullable();
            $table->unsignedInteger('position')->default(0);
            $table->integer('minutes')->nullable();
            $table->decimal('fee', 10, 2)->default(0);
            $table->boolean('paid')->default(false);
            $table->string('code')->nullable();
            $table->dateTime('due_at')->nullable();
            $table->dateTime('ends_at')->nullable();
            $table->foreignId('mechanic_id')->nullable()->constrained();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('repairs');
        Schema::dropIfExists('mechanics');
    }
};
