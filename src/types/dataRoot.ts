export type DataRootValidationResult = {
  valid: boolean;
  message: string;
  path: string;
  exists: boolean;
  hasExistingData: boolean;
  isCurrent: boolean;
};

export type SetDataRootInput = {
  newPath: string;
  migrateExisting: boolean;
  allowExistingData: boolean;
};

export type DataRootSwitchResult = {
  activeDataRoot: string;
  previousDataRoot: string;
  migrated: boolean;
  usedExistingData: boolean;
  message: string;
};

export type DataRootStatus = {
  activeDataRoot: string;
  defaultDataRoot: string;
  bootstrapConfigPath: string;
  hasBootstrapConfig: boolean;
  hasAppSqlite: boolean;
  hasProjectsDir: boolean;
};
