import java.io.File
import org.apache.tools.ant.taskdefs.condition.Os
import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.logging.LogLevel
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.TaskAction

open class BuildTask : DefaultTask() {
    @Input var rootDirRel: String? = null
    @Input var target: String? = null
    @Input var release: Boolean? = null

    @TaskAction
    fun assemble() {
        // Try to find npm - check nvm first, then system PATH
        val npmExecutable =
                try {
                    val nvmDir = File(System.getProperty("user.home"), ".nvm/versions/node")
                    if (nvmDir.exists() && nvmDir.isDirectory) {
                        nvmDir.listFiles()?.maxByOrNull { it.name }?.let { nodeVersion ->
                            File(nodeVersion, "bin/npm")
                                    .takeIf { it.exists() && it.canExecute() }
                                    ?.absolutePath
                        }
                    } else null
                } catch (e: Exception) {
                    null
                }
                        ?: File("/usr/local/bin/npm")
                                .takeIf { it.exists() && it.canExecute() }
                                ?.absolutePath
                                ?: File("/opt/homebrew/bin/npm")
                                .takeIf { it.exists() && it.canExecute() }
                                ?.absolutePath
                                ?: "npm" // Fallback to system PATH

        try {
            runTauriCli(npmExecutable)
        } catch (e: Exception) {
            if (Os.isFamily(Os.FAMILY_WINDOWS)) {
                runTauriCli("$npmExecutable.cmd")
            } else {
                throw e
            }
        }
    }

    fun runTauriCli(executablePath: String) {
        val rootDirRel = rootDirRel ?: throw GradleException("rootDirRel cannot be null")
        val target = target ?: throw GradleException("target cannot be null")
        val release = release ?: throw GradleException("release cannot be null")

        // Build the complete args list
        val commandArgs = mutableListOf("run", "--", "tauri", "android", "android-studio-script")
        if (project.logger.isEnabled(LogLevel.DEBUG)) {
            commandArgs.add("-vv")
        } else if (project.logger.isEnabled(LogLevel.INFO)) {
            commandArgs.add("-v")
        }
        if (release) {
            commandArgs.add("--release")
        }
        commandArgs.add("--target")
        commandArgs.add(target)

        project
                .exec {
                    workingDir = File(project.projectDir, rootDirRel)
                    executable = executablePath
                    args.addAll(commandArgs)
                }
                .assertNormalExitValue()
    }
}
