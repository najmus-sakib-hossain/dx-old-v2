/**
 * DX Generator Module
 * 
 * Exports all generator components for VS Code extension integration.
 * Requirements: 2.1, 2.2, 2.3, 2.4
 */

export { GeneratorTriggerProvider } from './triggerProvider';
export { TemplatePicker } from './templatePicker';
export { ParameterInput } from './parameterInput';
export { TemplateRegistry } from './templateRegistry';
export { registerGeneratorCommands } from './commands';
export { GeneratorHoverProvider, registerGeneratorHoverProvider } from './hoverProvider';
export { GeneratorStatusBar, registerStatusBarCommands } from './statusBar';
export * from './types';
